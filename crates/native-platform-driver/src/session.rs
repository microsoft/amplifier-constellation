use crate::{
    config::{self, Enrollment},
    data_read, service_application, setup, supervision,
};
use amplifier_native_platform::{
    installation::{self, ActionOutcome, ServiceAction},
    installation_exchange::{self, EntryRef, MutationOutcome},
    installation_tree,
    locking::InstallationLock,
    process,
    registration::{self, RegistrationOutcome},
};
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
};

const MAX_FRAME: usize = 16 * 1024 * 1024;

fn tree_profile_digest(
    name: &str,
    profile: &config::EnrolledTree,
    storage_root: &Path,
    lock_path: &Path,
) -> Result<String> {
    // Only protected enrollment contributes; caller-selected entry names do not
    // change the scope of a retained intent. Keep this tuple order stable.
    let bytes = serde_json::to_vec(&(
        name,
        &profile.root,
        storage_root,
        &profile.path,
        &profile.lock,
        lock_path,
    ))?;
    Ok(format!("{:x}", Sha256::digest(bytes)))
}

#[derive(Deserialize)]
struct Request {
    version: u32,
    id: String,
    #[serde(flatten)]
    operation: Operation,
}

#[derive(Deserialize)]
#[serde(tag = "op", deny_unknown_fields)]
enum Operation {
    #[serde(rename = "describe")]
    Describe,
    #[serde(rename = "lock.acquire")]
    LockAcquire { name: String },
    #[serde(rename = "lock.release")]
    LockRelease { name: String },
    #[serde(rename = "process.identity")]
    ProcessIdentity { pid: u32 },
    #[serde(rename = "process.matches", alias = "process.status")]
    ProcessMatches { identity: Value },
    #[serde(rename = "service.register")]
    ServiceRegister { name: String },
    #[serde(rename = "exchange.inspect")]
    ExchangeInspect {
        name: String,
        entry: Option<EntryRef>,
    },
    #[serde(rename = "exchange.prepare_pointer")]
    ExchangePrepare {
        name: String,
        prepared: EntryRef,
        target: EntryRef,
        expected_target: Value,
    },
    #[serde(rename = "exchange.apply")]
    ExchangeApply {
        name: String,
        incoming: EntryRef,
        retained: EntryRef,
        expected_current: Value,
        expected_incoming: Value,
    },
    #[serde(rename = "tree.inspect")]
    TreeInspect { name: String, entry: String },
    #[serde(rename = "tree.observe")]
    TreeObserve { name: String, entry: String },
    #[serde(rename = "tree.remove")]
    TreeRemove {
        name: String,
        entry: String,
        expected: Value,
    },
    #[serde(rename = "service.snapshot")]
    ServiceSnapshot { name: String },
    #[serde(rename = "service.action")]
    ServiceAction {
        name: String,
        action: ServiceAction,
        expected: Value,
    },
    #[serde(rename = "storage.write")]
    StorageWrite {
        root: String,
        path: String,
        bytes: Vec<u8>,
        #[serde(default)]
        create_only: bool,
    },
    #[serde(rename = "storage.write_data")]
    StorageWriteData {
        root: String,
        path: String,
        bytes: Vec<u8>,
    },
    #[serde(rename = "storage.read_data")]
    StorageReadData {
        root: String,
        path: String,
        max_bytes: Value,
    },
    #[serde(rename = "storage.remove")]
    StorageRemove { root: String, path: String },
    #[serde(rename = "storage.mkdir")]
    StorageMkdir { root: String, path: String },
    #[serde(rename = "process.launch")]
    ProcessLaunch {
        name: String,
        result: Option<String>,
    },
}

pub(crate) struct Outcome {
    kind: &'static str,
    result: Option<Value>,
    error: Option<Value>,
}
impl Outcome {
    pub(crate) fn ok(value: Value) -> Self {
        Self {
            kind: "ok",
            result: Some(value),
            error: None,
        }
    }
    pub(crate) fn failure(kind: &'static str, code: &str, message: impl ToString) -> Self {
        Self {
            kind,
            result: None,
            error: Some(json!({"code":code,"message":message.to_string()})),
        }
    }
    pub(crate) fn reply(self, id: &str) -> Value {
        let mut reply = json!({"version":1,"id":id,"outcome":self.kind});
        if let Some(result) = self.result {
            reply["result"] = result;
        }
        if let Some(error) = self.error {
            reply["error"] = error;
        }
        reply
    }
}

/// The fixed native wrapper is supplied only during installation-owned setup.
/// The in-process caller is Python, so current_exe() is not its wrapper identity.
struct DriverIdentity {
    path: PathBuf,
    canonical: PathBuf,
    digest: [u8; 32],
    require_private: bool,
}
impl DriverIdentity {
    fn capture(path: &Path, require_private: bool) -> Result<Self> {
        ensure!(path.is_absolute(), "Native driver path must be absolute");
        if require_private {
            config::protected_file(path)?;
        }
        let canonical = fs::canonicalize(path)?;
        ensure!(canonical.is_file(), "Native driver must be a regular file");
        if require_private {
            config::protected_file(&canonical)?;
        }
        let digest = crate::driver_digest::sha256(fs::read(&canonical)?);
        Ok(Self {
            path: path.to_owned(),
            canonical,
            digest,
            require_private,
        })
    }

    fn unchanged(&self) -> Result<()> {
        if self.require_private {
            config::protected_file(&self.path)?;
            config::protected_file(&self.canonical)?;
        }
        ensure!(
            fs::canonicalize(&self.path)? == self.canonical,
            "Installed native driver path changed"
        );
        let digest = crate::driver_digest::sha256(fs::read(&self.canonical)?);
        ensure!(
            digest == self.digest,
            "Installed native driver bytes changed"
        );
        Ok(())
    }
}

pub(crate) struct Session {
    enrollment: Enrollment,
    driver: DriverIdentity,
    locks: BTreeMap<String, InstallationLock>,
}
impl Session {
    pub(crate) fn new(config_path: &Path, driver_path: &Path) -> Result<Self> {
        Ok(Self {
            enrollment: Enrollment::load(config_path)?,
            driver: DriverIdentity::capture(driver_path, true)?,
            locks: BTreeMap::new(),
        })
    }

    fn from_current_executable(enrollment: Enrollment) -> Result<Self> {
        // CLI already executes this image; preserve its existing public binary
        // permissions rather than imposing the private-library caller policy.
        Ok(Self {
            enrollment,
            driver: DriverIdentity::capture(&std::env::current_exe()?, false)?,
            locks: BTreeMap::new(),
        })
    }

    pub(crate) fn held_locks(&self) -> usize {
        self.locks.len()
    }

    /// Only an entirely validated release may pass a poisoned ABI boundary.
    pub(crate) fn is_release(frame: &[u8]) -> bool {
        parse_request(frame)
            .is_ok_and(|request| matches!(request.operation, Operation::LockRelease { .. }))
    }

    pub(crate) fn request(&mut self, frame: &[u8]) -> Value {
        match parse_request(frame) {
            Ok(request) => match self.dispatch(request.operation) {
                Ok(outcome) => outcome.reply(&request.id),
                Err(error) => {
                    Outcome::failure("error", "observation_failed", error).reply(&request.id)
                }
            },
            Err((id, message)) => {
                Outcome::failure("refused", "invalid_request", message).reply(&id)
            }
        }
    }

    fn dispatch(&mut self, op: Operation) -> Result<Outcome> {
        // Releasing this process's existing handle needs no authority from a new
        // configuration and must not strand a lock after an owner update.
        if let Operation::LockRelease { name } = op {
            if self.locks.remove(&name).is_none() {
                return Ok(Outcome::failure(
                    "refused",
                    "not_held",
                    "This invocation does not hold that lock",
                ));
            }
            return Ok(Outcome::ok(json!({})));
        }
        // A release must remain available after driver/configuration drift;
        // every other dispatch stays bound to the originally selected wrapper.
        if let Err(error) = self.driver.unchanged() {
            return Ok(Outcome::failure("refused", "driver_changed", error));
        }
        // Never continue against an owner's replaced configuration.
        if let Err(e) = self.enrollment.unchanged() {
            return Ok(Outcome::failure("refused", "configuration_changed", e));
        }
        let cfg = &self.enrollment.config;
        match op {
            Operation::Describe => Ok(Outcome::ok(
                json!({"protocol":1,"platform":std::env::consts::OS,"architecture":std::env::consts::ARCH,"operations":["describe","lock.acquire","lock.release","process.identity","process.matches","process.status","service.snapshot","service.action","service.register","exchange.inspect","exchange.prepare_pointer","exchange.apply","tree.inspect","tree.observe","tree.remove","storage.write","storage.write_data","storage.read_data","storage.remove","storage.mkdir","process.launch"],"source_pointer_exchange":1,"service_application_identity":1,"regenerable_tree_removal":1,"regenerable_tree_observation":1,"private_data_publication":1,"private_data_read":1}),
            )),
            Operation::LockAcquire { name } => {
                let path = cfg.locks.get(&name).context("Unenrolled lock")?;
                config::protected_directory(path.parent().context("Lock parent missing")?)?;
                config::path_chain(path)?;
                if self.locks.contains_key(&name) {
                    return Ok(Outcome::failure(
                        "refused",
                        "already_held",
                        "This invocation already holds that lock",
                    ));
                }
                match InstallationLock::try_acquire(path)? {
                    Some(lock) => {
                        self.locks.insert(name, lock);
                        Ok(Outcome::ok(json!({})))
                    }
                    None => Ok(Outcome::failure(
                        "busy",
                        "lock_contended",
                        "Another invocation holds the installation lock",
                    )),
                }
            }
            Operation::LockRelease { .. } => {
                unreachable!("release handled before enrollment check")
            }
            Operation::ProcessIdentity { pid } => {
                Ok(Outcome::ok(process::identity(pid)?.unwrap_or(Value::Null)))
            }
            Operation::ProcessMatches { identity } => {
                Ok(Outcome::ok(json!({"matches":process::matches(&identity)?})))
            }
            Operation::ServiceRegister { name } => {
                let service = cfg.services.get(&name).context("Unenrolled service")?;
                let profile = cfg
                    .registrations
                    .get(&name)
                    .context("Unenrolled service registration")?;
                Ok(match registration::register(service, profile)? {
                    RegistrationOutcome::Registered { created } => {
                        Outcome::ok(json!({"created":created}))
                    }
                    RegistrationOutcome::Refused { code, message } => {
                        Outcome::failure("refused", &code, message)
                    }
                    RegistrationOutcome::Unknown { code, message } => {
                        Outcome::failure("unknown", &code, message)
                    }
                })
            }
            Operation::ExchangeInspect { name, entry } => {
                let exchange = cfg
                    .exchanges
                    .get(&name)
                    .context("Unenrolled source exchange")?;
                Ok(Outcome::ok(installation_exchange::inspect(
                    &exchange.profile,
                    entry.as_ref(),
                )?))
            }
            Operation::ExchangePrepare {
                name,
                prepared,
                target,
                expected_target,
            } => {
                let exchange = cfg
                    .exchanges
                    .get(&name)
                    .context("Unenrolled source exchange")?;
                if !self.locks.contains_key(&exchange.lock) {
                    return Ok(Outcome::failure(
                        "refused",
                        "lock_not_held",
                        "Hold the configured exchange lock for the whole critical section",
                    ));
                }
                Ok(exchange_outcome(installation_exchange::prepare_pointer(
                    &exchange.profile,
                    &prepared,
                    &target,
                    &expected_target,
                )?))
            }
            Operation::ExchangeApply {
                name,
                incoming,
                retained,
                expected_current,
                expected_incoming,
            } => {
                let exchange = cfg
                    .exchanges
                    .get(&name)
                    .context("Unenrolled source exchange")?;
                if !self.locks.contains_key(&exchange.lock) {
                    return Ok(Outcome::failure(
                        "refused",
                        "lock_not_held",
                        "Hold the configured exchange lock for the whole critical section",
                    ));
                }
                Ok(exchange_outcome(installation_exchange::exchange(
                    &exchange.profile,
                    &incoming,
                    &retained,
                    &expected_current,
                    &expected_incoming,
                )?))
            }
            Operation::TreeInspect { name, entry } => {
                if let Err(error) = installation_tree::validate_entry(&entry) {
                    return Ok(Outcome::failure("refused", "invalid_tree_entry", error));
                }
                let root = self.enrollment.tree_directory(&name)?;
                Ok(Outcome::ok(installation_tree::inspect(&root, &entry)?))
            }
            Operation::TreeObserve { name, entry } => {
                let profile = cfg
                    .regenerable_trees
                    .get(&name)
                    .context("Unenrolled regenerable tree")?;
                if !self.locks.contains_key(&profile.lock) {
                    return Ok(Outcome::failure(
                        "refused",
                        "lock_not_held",
                        "Hold the configured tree lock across intent reconciliation",
                    ));
                }
                if let Err(error) = installation_tree::validate_entry(&entry) {
                    return Ok(Outcome::failure("refused", "invalid_tree_entry", error));
                }
                let root = self.enrollment.tree_directory(&name)?;
                let digest = tree_profile_digest(
                    &name,
                    profile,
                    cfg.roots
                        .get(&profile.root)
                        .context("Unenrolled tree root")?,
                    cfg.locks
                        .get(&profile.lock)
                        .context("Unenrolled tree lock")?,
                )?;
                Ok(Outcome::ok(installation_tree::observe(
                    &root, &entry, &digest,
                )?))
            }
            Operation::TreeRemove {
                name,
                entry,
                expected,
            } => {
                let profile = cfg
                    .regenerable_trees
                    .get(&name)
                    .context("Unenrolled regenerable tree")?;
                if !self.locks.contains_key(&profile.lock) {
                    return Ok(Outcome::failure(
                        "refused",
                        "lock_not_held",
                        "Hold the configured tree lock across reference checks, journal and removal",
                    ));
                }
                if let Err(error) = installation_tree::validate_entry(&entry) {
                    return Ok(Outcome::failure("refused", "invalid_tree_entry", error));
                }
                let root = self.enrollment.tree_directory(&name)?;
                let protected_parents = cfg
                    .locks
                    .values()
                    .map(PathBuf::as_path)
                    .chain(std::iter::once(self.enrollment.path.as_path()))
                    .map(|path| {
                        path.parent()
                            .map(PathBuf::from)
                            .context("Installation control path needs a parent")
                    })
                    .collect::<Result<Vec<_>>>()?;
                Ok(
                    match installation_tree::remove(&root, &entry, &expected, &protected_parents)? {
                        MutationOutcome::Applied { state } => Outcome::ok(state),
                        MutationOutcome::Refused { reason } => {
                            Outcome::failure("refused", "tree_precondition", reason)
                        }
                        MutationOutcome::Unknown { phase, error } => {
                            Outcome::failure("unknown", phase, error)
                        }
                    },
                )
            }
            Operation::ServiceSnapshot { name } => {
                let mut snapshot =
                    installation::snapshot(cfg.services.get(&name).context("Unenrolled service")?)?;
                service_application::augment(
                    &self.enrollment,
                    &self.driver.canonical,
                    &name,
                    &mut snapshot,
                )?;
                Ok(Outcome::ok(snapshot))
            }
            Operation::ServiceAction {
                name,
                action,
                expected,
            } => {
                let service = cfg.services.get(&name).context("Unenrolled service")?;
                let mut expected_native = expected.clone();
                let application_bound = cfg.service_applications.contains_key(&name);
                if application_bound {
                    expected_native
                        .as_object_mut()
                        .context("Snapshot must be an object")?
                        .remove("application");
                }
                let outcome = installation::request_state_checked(
                    service,
                    action,
                    &expected_native,
                    |native| {
                        if !application_bound {
                            return Ok(None);
                        }
                        validate_application_action(
                            &self.enrollment,
                            &self.driver.canonical,
                            &name,
                            action,
                            &expected,
                            native,
                        )
                    },
                )?;
                match outcome {
                    ActionOutcome::Accepted => Ok(Outcome::ok(json!({"accepted":true}))),
                    ActionOutcome::Refused { code, message } => {
                        Ok(Outcome::failure("refused", &code, message))
                    }
                    ActionOutcome::Unknown { code, message } => {
                        Ok(Outcome::failure("unknown", &code, message))
                    }
                }
            }
            Operation::StorageWrite {
                root,
                path,
                bytes,
                create_only,
            } => {
                let path = match self.enrollment.receipt(&root, &path) {
                    Ok(p) => p,
                    Err(e) => return Ok(Outcome::failure("refused", "invalid_receipt", e)),
                };
                if create_only && path.exists() {
                    return Ok(Outcome::failure(
                        "refused",
                        "already_exists",
                        "Receipt already exists",
                    ));
                }
                let written = if create_only {
                    amplifier_native_platform::private_create(&path, &bytes)
                } else {
                    amplifier_native_platform::private_write(&path, &bytes)
                };
                Ok(match written {
                    Ok(()) => Outcome::ok(json!({})),
                    Err(e) => Outcome::failure("unknown", "write_unconfirmed", e),
                })
            }
            Operation::StorageWriteData { root, path, bytes } => {
                let path = match self.enrollment.receipt(&root, &path) {
                    Ok(path) => path,
                    Err(error) => {
                        return Ok(Outcome::failure("refused", "invalid_receipt", error));
                    }
                };
                // Explicit data publication only. Strict writes and executable
                // replacement retain their existing lifecycle and share rules.
                Ok(
                    match amplifier_native_platform::private_write_data(&path, &bytes) {
                        Ok(()) => Outcome::ok(json!({})),
                        Err(error) => Outcome::failure("unknown", "write_unconfirmed", error),
                    },
                )
            }
            Operation::StorageReadData {
                root,
                path,
                max_bytes,
            } => {
                let Some(limit) = data_read::limit(&max_bytes) else {
                    return Ok(Outcome::failure(
                        "refused",
                        "invalid_read_limit",
                        "max_bytes must be an integer from 1 through 1048576",
                    ));
                };
                let resolved = match self.enrollment.receipt(&root, &path) {
                    Ok(path) => path,
                    Err(error) => return Ok(Outcome::failure("refused", "invalid_receipt", error)),
                };
                Ok(match data_read::read(&resolved, limit) {
                    Ok(None) => match self.enrollment.receipt(&root, &path) {
                        Ok(_) => Outcome::ok(json!({"present":false})),
                        Err(error) => Outcome::failure("refused", "invalid_receipt", error),
                    },
                    Ok(Some(bytes)) => Outcome::ok(json!({"present":true,"bytes":bytes})),
                    Err(data_read::ReadError::TooLarge) => Outcome::failure(
                        "refused",
                        "data_too_large",
                        "Data snapshot exceeds max_bytes",
                    ),
                    Err(data_read::ReadError::Io(error)) => {
                        Outcome::failure("error", "data_read_failed", error)
                    }
                })
            }
            Operation::StorageMkdir { root, path } => {
                let path = match self.enrollment.directory(&root, &path) {
                    Ok(path) => path,
                    Err(error) => {
                        return Ok(Outcome::failure("refused", "invalid_directory", error));
                    }
                };
                // Create exactly one directory with its private owner policy in
                // place from birth. Never repair an existing entry or create
                // parents; a concurrent creator must pass the same validation.
                let created = match amplifier_native_platform::private_create_dir(&path) {
                    Ok(()) => true,
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => false,
                    Err(error) => {
                        return Ok(Outcome::failure("unknown", "directory_unconfirmed", error));
                    }
                };
                let verified = (|| -> Result<()> {
                    config::protected_directory(&path)?;
                    #[cfg(unix)]
                    if created {
                        fs::File::open(path.parent().context("Missing parent")?)?.sync_all()?;
                    }
                    Ok(())
                })();
                Ok(match verified {
                    Ok(()) => Outcome::ok(json!({})),
                    Err(error) if !created => {
                        Outcome::failure("refused", "invalid_directory", error)
                    }
                    Err(error) => Outcome::failure("unknown", "directory_unconfirmed", error),
                })
            }
            Operation::StorageRemove { root, path } => {
                let path = match self.enrollment.receipt(&root, &path) {
                    Ok(p) => p,
                    Err(e) => return Ok(Outcome::failure("refused", "invalid_receipt", e)),
                };
                if !path.exists() {
                    return Ok(Outcome::ok(json!({"absent":true})));
                }
                let removal = (|| -> Result<()> {
                    fs::remove_file(&path)?;
                    #[cfg(unix)]
                    fs::File::open(path.parent().context("Missing parent")?)?.sync_all()?;
                    // Windows DeleteFile completion commits removal through the filesystem;
                    // it has no portable directory-fsync equivalent.
                    Ok(())
                })();
                Ok(match removal {
                    Ok(()) => Outcome::ok(json!({"absent":true})),
                    Err(e) => Outcome::failure("unknown", "remove_unconfirmed", e),
                })
            }
            Operation::ProcessLaunch { name, result } => {
                if let Err(e) = self.enrollment.command(&name, result.as_deref()) {
                    return Ok(Outcome::failure("refused", "invalid_command", e));
                }
                Ok(
                    match supervision::launch(
                        &self.enrollment,
                        &self.driver.canonical,
                        &name,
                        result.as_deref(),
                    ) {
                        Ok(identity) => Outcome::ok(identity),
                        Err(e) => Outcome::failure("unknown", "launch_unconfirmed", e),
                    },
                )
            }
        }
    }
}

fn exchange_outcome(outcome: MutationOutcome) -> Outcome {
    match outcome {
        MutationOutcome::Applied { state } => Outcome::ok(state),
        MutationOutcome::Refused { reason } => {
            Outcome::failure("refused", "source_changed", reason)
        }
        MutationOutcome::Unknown { phase, error } => Outcome::failure("unknown", phase, error),
    }
}

/// Validate exactly the same request schema for the CLI and in-process ABI.
fn parse_request(frame: &[u8]) -> std::result::Result<Request, (String, String)> {
    if frame.len() > MAX_FRAME {
        return Err((String::new(), "Invalid or oversized request frame".into()));
    }
    let parsed: Value =
        serde_json::from_slice(frame).map_err(|error| (String::new(), error.to_string()))?;
    let id = parsed
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let fields = match parsed.get("op").and_then(Value::as_str) {
        Some("describe") => &["version", "id", "op"][..],
        Some("lock.acquire" | "lock.release" | "service.snapshot" | "service.register") => {
            &["version", "id", "op", "name"]
        }
        Some("process.identity") => &["version", "id", "op", "pid"],
        Some("process.matches" | "process.status") => &["version", "id", "op", "identity"],
        Some("exchange.inspect") => &["version", "id", "op", "name", "entry"],
        Some("tree.inspect" | "tree.observe") => &["version", "id", "op", "name", "entry"],
        Some("tree.remove") => &["version", "id", "op", "name", "entry", "expected"],
        Some("exchange.prepare_pointer") => &[
            "version",
            "id",
            "op",
            "name",
            "prepared",
            "target",
            "expected_target",
        ],
        Some("exchange.apply") => &[
            "version",
            "id",
            "op",
            "name",
            "incoming",
            "retained",
            "expected_current",
            "expected_incoming",
        ],
        Some("service.action") => &["version", "id", "op", "name", "action", "expected"],
        Some("storage.write") => &[
            "version",
            "id",
            "op",
            "root",
            "path",
            "bytes",
            "create_only",
        ],
        Some("storage.write_data") => &["version", "id", "op", "root", "path", "bytes"],
        Some("storage.read_data") => &["version", "id", "op", "root", "path", "max_bytes"],
        Some("storage.remove" | "storage.mkdir") => &["version", "id", "op", "root", "path"],
        Some("process.launch") => &["version", "id", "op", "name", "result"],
        _ => &[],
    };
    let known_fields = parsed
        .as_object()
        .is_some_and(|m| m.keys().all(|k| fields.contains(&k.as_str())));
    if !known_fields {
        return Err((id, "Unrecognized operation or request field".into()));
    }
    match serde_json::from_value::<Request>(parsed) {
        Ok(request)
            if request.version == 1 && !request.id.is_empty() && request.id.len() <= 128 =>
        {
            Ok(request)
        }
        Ok(_) => Err((id, "Unsupported version or invalid request identity".into())),
        Err(error) => Err((id, error.to_string())),
    }
}

fn serve(enrollment: Enrollment) -> Result<()> {
    let mut session = Session::from_current_executable(enrollment)?;
    let stdin = io::stdin();
    let mut input = stdin.lock();
    let mut output = io::stdout().lock();
    loop {
        let mut line = Vec::new();
        // Limit while reading, rather than allocating an unbounded line first.
        let read = io::Read::take(&mut input, MAX_FRAME as u64 + 1).read_until(b'\n', &mut line)?;
        if read == 0 {
            break;
        }
        ensure!(
            line.len() <= MAX_FRAME && line.last() == Some(&b'\n'),
            "Invalid or oversized request frame"
        );
        // Preserve the executable transport's malformed-JSON termination.
        let _: Value = serde_json::from_slice(&line)?;
        let response = session.request(&line);
        serde_json::to_writer(&mut output, &response)?;
        output.write_all(b"\n")?;
        output.flush()?;
    }
    Ok(())
}

fn run() -> Result<i32> {
    let mut args = std::env::args_os().skip(1);
    let first = args.next();
    if first.as_deref() == Some(std::ffi::OsStr::new("initialize")) {
        ensure!(args.next().is_none(), "Unexpected setup argument");
        setup::run()?;
        return Ok(0);
    }
    ensure!(
        first.as_deref() == Some(std::ffi::OsStr::new("--config")),
        "Usage: constellation-native-driver initialize | --config PATH serve|exec --command NAME"
    );
    let path = PathBuf::from(args.next().context("Configuration path required")?);
    let enrollment = Enrollment::load(&path)?;
    let mode = args.next().context("Operation mode required")?;
    if mode == "serve" {
        ensure!(args.next().is_none(), "Unexpected argument");
        serve(enrollment)?;
        return Ok(0);
    }
    if mode == "service-run" || mode == "internal-service-execute" {
        ensure!(
            args.next().as_deref() == Some(std::ffi::OsStr::new("--service")),
            "Service name required"
        );
        let name = args
            .next()
            .context("Missing service")?
            .into_string()
            .map_err(|_| anyhow::anyhow!("Invalid service name"))?;
        ensure!(args.next().is_none(), "Unexpected argument");
        return if mode == "service-run" {
            service_application::run(&enrollment, &name)
        } else {
            service_application::execute(&enrollment, &name)
        };
    }
    #[cfg(unix)]
    if mode == "internal-watch" {
        ensure!(args.next().is_none(), "Unexpected argument");
        return supervision::watch();
    }
    ensure!(
        mode == "exec" || mode == "internal-detached" || mode == "internal-execute",
        "Unknown mode"
    );
    ensure!(
        args.next().as_deref() == Some(std::ffi::OsStr::new("--command")),
        "Command name required"
    );
    let name = args
        .next()
        .context("Command name missing")?
        .into_string()
        .map_err(|_| anyhow::anyhow!("Invalid command name"))?;
    let result = match args.next() {
        Some(flag) if flag == "--result" => Some(
            args.next()
                .context("Result path missing")?
                .into_string()
                .map_err(|_| anyhow::anyhow!("Invalid result path"))?,
        ),
        Some(_) => anyhow::bail!("Unexpected argument"),
        None => None,
    };
    ensure!(args.next().is_none(), "Unexpected argument");
    if mode == "internal-execute" {
        return supervision::execute(&enrollment, &name, result.as_deref());
    }
    supervision::run(&enrollment, &name, result.as_deref(), mode == "exec")
}

pub fn main_entry() {
    match run() {
        Ok(code) => std::process::exit(code),
        Err(error) => {
            eprintln!("Native installation driver: {error:#}");
            std::process::exit(1);
        }
    }
}

fn validate_application_action(
    enrollment: &Enrollment,
    driver: &Path,
    name: &str,
    action: ServiceAction,
    expected: &Value,
    native: &Value,
) -> Result<Option<ActionOutcome>> {
    let mut current = native.clone();
    service_application::augment(enrollment, driver, name, &mut current)?;
    if current != *expected {
        return Ok(Some(ActionOutcome::Refused {
            code: "stale_snapshot".into(),
            message: "Service/application generation changed".into(),
        }));
    }
    if current["application"]["status"] == "unconfirmed"
        && !(action == ServiceAction::Stop
            && service_application::backoff_stop_allowed(enrollment, name, native)?)
    {
        return Ok(Some(ActionOutcome::Refused {
            code: "application_unconfirmed".into(),
            message: "Cannot establish owned service application".into(),
        }));
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn application_backoff_allows_stop_only_when_no_owned_process_is_live() {
        let temporary = match std::env::var_os("CONSTELLATION_NATIVE_TEST_ROOT") {
            Some(root) => tempfile::tempdir_in(root).unwrap(),
            None => tempfile::tempdir().unwrap(),
        };
        let root = temporary.path().canonicalize().unwrap();
        amplifier_native_platform::private_dir(&root).unwrap();
        let config_path = root.join("owner.json");
        let receipt_path = root.join("application.json");
        let exe = std::env::current_exe().unwrap();
        let mut data = json!({
            "version": 1,
            "services": {
                "controller": {
                    "manager": if cfg!(windows) { "scheduled_task" } else if cfg!(target_os = "macos") { "launch_agent" } else { "systemd_user" },
                    "name": "unused-fixture",
                    "definition_path": null
                }
            },
            "service_applications": {
                "controller": {
                    "executable": exe,
                    "args": [],
                    "cwd": root,
                    "identity_path": receipt_path
                }
            }
        });
        data["registrations"] = json!({
            "controller": {
                "executable": exe,
                "args": ["--config", config_path, "service-run", "--service", "controller"],
                "cwd": root,
                "description": "Fixture service",
                "autostart": true,
                "restart_on_failure": true
            }
        });
        amplifier_native_platform::private_write(&config_path, &serde_json::to_vec(&data).unwrap())
            .unwrap();
        let enrollment = Enrollment::load(&config_path).unwrap();

        for native in [
            json!({
                "active": null,
                "transitioning": true,
                "processes": [],
                "native": {"ActiveState": "activating", "SubState": "auto-restart"}
            }),
            json!({
                "active": null,
                "transitioning": true,
                "processes": [],
                "native": {"properties": {"state": "spawn scheduled"}}
            }),
        ] {
            let mut expected = native.clone();
            service_application::augment(&enrollment, &exe, "controller", &mut expected).unwrap();
            assert_eq!(expected["application"]["status"], "unconfirmed");
            assert!(
                validate_application_action(
                    &enrollment,
                    &exe,
                    "controller",
                    ServiceAction::Stop,
                    &expected,
                    &native,
                )
                .unwrap()
                .is_none()
            );
            assert!(matches!(
                validate_application_action(
                    &enrollment,
                    &exe,
                    "controller",
                    ServiceAction::Start,
                    &expected,
                    &native,
                )
                .unwrap(),
                Some(ActionOutcome::Refused { code, .. }) if code == "application_unconfirmed"
            ));
        }

        // A live retained process still blocks Stop as unconfirmed.
        let live = amplifier_native_platform::process::identity(std::process::id())
            .unwrap()
            .unwrap();
        amplifier_native_platform::private_write(
            &receipt_path,
            &serde_json::to_vec(
                &json!({"schema":1,"service":"controller","supervisor":live,"application":live}),
            )
            .unwrap(),
        )
        .unwrap();
        let backoff = json!({
            "active": null,
            "transitioning": true,
            "processes": [],
            "native": {"ActiveState": "activating", "SubState": "auto-restart"}
        });
        let mut expected = backoff.clone();
        service_application::augment(&enrollment, &exe, "controller", &mut expected).unwrap();
        assert!(matches!(
            validate_application_action(
                &enrollment,
                &exe,
                "controller",
                ServiceAction::Stop,
                &expected,
                &backoff,
            )
            .unwrap(),
            Some(ActionOutcome::Refused { code, .. }) if code == "application_unconfirmed"
        ));

        // A drifted snapshot is refused as stale_snapshot before considering backoff Stop.
        let mut drifted = expected.clone();
        drifted["native"]["SubState"] = json!("dead");
        assert!(matches!(
            validate_application_action(
                &enrollment,
                &exe,
                "controller",
                ServiceAction::Stop,
                &drifted,
                &backoff,
            )
            .unwrap(),
            Some(ActionOutcome::Refused { code, .. }) if code == "stale_snapshot"
        ));

        // An uninspectable receipt path (e.g. parent replaced by a regular file after load)
        // fails closed rather than treating the receipt as absent.
        let bad_parent = root.join("receipt-parent");
        amplifier_native_platform::private_dir(&bad_parent).unwrap();
        let bad_receipt = bad_parent.join("nested.json");
        data["service_applications"]["controller"]["identity_path"] = json!(bad_receipt);
        let bad_config = root.join("owner-bad.json");
        amplifier_native_platform::private_write(&bad_config, &serde_json::to_vec(&data).unwrap())
            .unwrap();
        let bad_enrollment = Enrollment::load(&bad_config).unwrap();
        std::fs::remove_dir(&bad_parent).unwrap();
        amplifier_native_platform::private_write(&bad_parent, b"not a directory").unwrap();
        assert!(
            !service_application::backoff_stop_allowed(&bad_enrollment, "controller", &backoff)
                .unwrap()
        );
    }

    #[test]
    fn tree_scope_digest_binds_every_enrolled_profile_field() {
        let fields = [
            "stages",
            "state",
            "owner-state",
            "stages-dir",
            "installation",
            "owner.lock",
        ];
        let digest = |values: [&str; 6]| {
            tree_profile_digest(
                values[0],
                &config::EnrolledTree {
                    root: values[1].into(),
                    path: values[3].into(),
                    lock: values[4].into(),
                },
                Path::new(values[2]),
                Path::new(values[5]),
            )
            .unwrap()
        };
        let expected = digest(fields);
        assert_eq!(expected.len(), 64);
        assert_eq!(digest(fields), expected);
        for index in 0..fields.len() {
            let mut changed = fields;
            changed[index] = "other";
            assert_ne!(digest(changed), expected, "Field {index} was not bound");
        }
    }

    #[test]
    fn tree_observation_accepts_only_its_fixed_request_fields() {
        assert!(matches!(
            serde_json::from_value::<Operation>(json!({
                "op":"tree.observe","name":"stages","entry":"candidate"
            }))
            .unwrap(),
            Operation::TreeObserve { .. }
        ));
        assert!(
            serde_json::from_value::<Operation>(json!({
                "op":"tree.observe","name":"stages","entry":"candidate","expected":null
            }))
            .is_err()
        );
    }
}
