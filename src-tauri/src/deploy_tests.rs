use super::*;
use crate::packrunner;
use std::collections::{HashMap, HashSet};
use std::io::Write;

fn temp_dir(label: &str) -> PathBuf {
    let path =
        std::env::temp_dir().join(format!("yebian-deploy-{label}-{}", Uuid::new_v4().simple()));
    fs::create_dir_all(&path).unwrap();
    path
}

fn write_zip(path: &Path, names: &[&str]) {
    let files = names
        .iter()
        .map(|name| (*name, b"test".as_slice()))
        .collect::<Vec<_>>();
    write_zip_files(path, &files);
}

fn write_zip_files(path: &Path, files: &[(&str, &[u8])]) {
    let file = fs::File::create(path).unwrap();
    let mut writer = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    for (name, content) in files {
        writer.start_file(*name, options).unwrap();
        writer.write_all(content).unwrap();
    }
    writer.finish().unwrap();
}

#[derive(Default)]
struct FakeRemote {
    dirs: Mutex<HashSet<String>>,
    files: Mutex<HashMap<String, Vec<u8>>>,
    uploaded: Mutex<Vec<String>>,
    ops: Mutex<Vec<String>>,
    fail_upload: Mutex<Option<String>>,
    fail_verify: Mutex<Option<String>>,
    fail_shell_contains: Mutex<Option<String>>,
    fail_write_contains: Mutex<Option<String>>,
    fail_remove_contains: Mutex<Option<String>>,
}

impl FakeRemote {
    fn new() -> Self {
        let fake = Self::default();
        fake.ensure_dir("/");
        fake
    }

    fn ensure_dir(&self, path: &str) {
        let mut dirs = self.dirs.lock().unwrap();
        ensure_dir_locked(&mut dirs, path);
    }

    fn put_file(&self, path: &str, bytes: &[u8]) {
        let mut dirs = self.dirs.lock().unwrap();
        if let Some((parent, _)) = path.rsplit_once('/') {
            ensure_dir_locked(&mut dirs, if parent.is_empty() { "/" } else { parent });
        }
        drop(dirs);
        self.files
            .lock()
            .unwrap()
            .insert(path.to_string(), bytes.to_vec());
    }

    fn file(&self, path: &str) -> Option<Vec<u8>> {
        self.files.lock().unwrap().get(path).cloned()
    }

    fn has(&self, path: &str) -> bool {
        self.files.lock().unwrap().contains_key(path) || self.dirs.lock().unwrap().contains(path)
    }

    fn record(&self, op: &str, path: &str) {
        self.ops.lock().unwrap().push(format!("{op} {path}"));
    }

    fn take_ops(&self) -> Vec<String> {
        std::mem::take(&mut *self.ops.lock().unwrap())
    }

    fn set_failure(slot: &Mutex<Option<String>>, value: &str) {
        *slot.lock().unwrap() = Some(value.to_string());
    }

    fn take_failure(slot: &Mutex<Option<String>>, value: &str) -> bool {
        let mut guard = slot.lock().unwrap();
        if guard
            .as_deref()
            .is_some_and(|pattern| value.contains(pattern))
        {
            *guard = None;
            true
        } else {
            false
        }
    }

    fn paths_stay_under_roots(&self, roots: &[&str]) -> bool {
        let dirs = self.dirs.lock().unwrap();
        let files = self.files.lock().unwrap();
        let valid_dir = |path: &str| {
            roots.iter().any(|root| {
                path == *root
                    || path.starts_with(&format!("{root}/"))
                    || root.starts_with(&format!("{path}/"))
            })
        };
        let valid_file = |path: &str| {
            roots
                .iter()
                .any(|root| path.starts_with(&format!("{root}/")))
        };
        dirs.iter().all(|path| valid_dir(path)) && files.keys().all(|path| valid_file(path))
    }
}

fn ensure_dir_locked(dirs: &mut HashSet<String>, path: &str) {
    let mut current = String::new();
    for part in path
        .trim_matches('/')
        .split('/')
        .filter(|part| !part.is_empty())
    {
        current.push('/');
        current.push_str(part);
        dirs.insert(current.clone());
    }
}

impl RemoteOps for FakeRemote {
    fn exists<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, bool> {
        Box::pin(async move { Ok(self.has(path)) })
    }

    fn create_dir<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            self.ensure_dir(path);
            Ok(())
        })
    }

    fn read_file<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, Vec<u8>> {
        Box::pin(async move {
            self.record("read", path);
            self.file(path)
                .ok_or_else(|| format!("模拟远端缺少文件：{path}"))
        })
    }

    fn write_bytes<'a>(&'a self, path: &'a str, bytes: &'a [u8]) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            self.record("write", path);
            if Self::take_failure(&self.fail_write_contains, path) {
                return Err(format!("模拟写入失败：{path}"));
            }
            self.put_file(path, bytes);
            Ok(())
        })
    }

    fn remove_file<'a>(&'a self, path: &'a str) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            self.record("remove", path);
            if Self::take_failure(&self.fail_remove_contains, path) {
                return Err(format!("模拟删除失败：{path}"));
            }
            if self.files.lock().unwrap().remove(path).is_none() {
                return Err(format!("模拟远端文件不存在：{path}"));
            }
            Ok(())
        })
    }

    fn upload_file<'a>(
        &'a self,
        local: &'a Path,
        remote: &'a str,
        label: &'a str,
        _request_id: &'a str,
        token: &'a CancellationToken,
        _percent: u8,
    ) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            if token.is_cancelled() {
                return Err("已取消".into());
            }
            if Self::take_failure(&self.fail_upload, label) {
                return Err("模拟上传失败".into());
            }
            if let Some((parent, _)) = remote.rsplit_once('/') {
                if !self.dirs.lock().unwrap().contains(parent) {
                    return Err(format!("模拟远端父目录不存在：{parent}"));
                }
            }
            let bytes = fs::read(local).map_err(|error| format!("读取本地文件失败：{error}"))?;
            self.put_file(remote, &bytes);
            self.uploaded.lock().unwrap().push(remote.to_string());
            Ok(())
        })
    }

    fn verify_sha256<'a>(
        &'a self,
        remote_path: &'a str,
        expected: &'a str,
        label: &'a str,
        token: &'a CancellationToken,
    ) -> RemoteFuture<'a, ()> {
        Box::pin(async move {
            if token.is_cancelled() {
                return Err("已取消".into());
            }
            if Self::take_failure(&self.fail_verify, label) {
                return Err(format!("模拟 {label} SHA256 不一致"));
            }
            let bytes = self
                .file(remote_path)
                .ok_or_else(|| format!("模拟远端缺少文件：{remote_path}"))?;
            let mut hasher = Sha256::new();
            hasher.update(&bytes);
            let actual = hex::encode(hasher.finalize());
            if actual != expected {
                return Err(format!("远端 {label} SHA256 不一致"));
            }
            Ok(())
        })
    }

    fn run_shell<'a>(
        &'a self,
        command: &'a str,
        _request_id: &'a str,
        _stage: &'a str,
        _percent: u8,
        _token: &'a CancellationToken,
        _log: &'a mut Vec<String>,
        _timeout: Duration,
    ) -> RemoteFuture<'a, String> {
        Box::pin(async move {
            if Self::take_failure(&self.fail_shell_contains, command) {
                return Err("模拟远端命令失败".into());
            }
            Ok(String::new())
        })
    }
}

#[test]
fn remote_root_rejects_root_and_traversal() {
    assert!(normalize_remote_root("/docker/site/model").is_ok());
    assert!(normalize_remote_root("/").is_err());
    assert!(normalize_remote_root("relative/path").is_err());
    assert!(normalize_remote_root("/docker/../etc").is_err());
    assert!(normalize_remote_root("/docker/site/模型").is_err());
}

#[test]
fn remote_paths_only_target_declared_site_directories() {
    let plan = RemotePlan::new("/docker/site/model").unwrap();
    assert_eq!(plan.root, "/docker/site/model");
    let sdk = RemotePlan::sibling("/docker/site/model", "portal-auth-sdk").unwrap();
    assert_eq!(sdk.root, "/docker/site/portal-auth-sdk");
}

#[test]
fn sdk_remote_root_is_a_sibling_of_the_main_site() {
    let plan = RemotePlan::sibling("/docker/site/model", "portal-auth-sdk").unwrap();
    assert_eq!(plan.root, "/docker/site/portal-auth-sdk");
}

#[test]
fn script_must_be_a_local_shell_file() {
    assert!(validate_script("restart.sh").is_ok());
    assert!(validate_script("scripts/restart.sh").is_ok());
    assert!(validate_script("../restart.sh").is_err());
    assert!(validate_script("/tmp/restart.sh").is_err());
    assert!(validate_script("restart.php").is_err());
    assert!(validate_script("restart.sh; rm -rf /").is_err());
}

#[test]
fn zip_plan_detects_packrunner_wrapper() {
    let root = temp_dir("zip-wrapper");
    let path = root.join("dist.zip");
    write_zip(
        &path,
        &["dist/production/index.html", "dist/production/js/app.js"],
    );
    let plan = inspect_zip(&path, None, &["index.html"]).unwrap();
    assert_eq!(plan.strip_components, 2);
    assert_eq!(plan.source_prefix, "dist/production");
    assert_eq!(plan.entries, 2);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn zip_plan_detects_flat_dist_wrapper() {
    let root = temp_dir("zip-flat");
    let path = root.join("dist.zip");
    write_zip(&path, &["dist/index.html", "dist/assets/index.js"]);
    let plan = inspect_zip(&path, None, &["index.html"]).unwrap();
    assert_eq!(plan.strip_components, 1);
    assert_eq!(plan.source_prefix, "dist");
    assert_eq!(plan.entries, 2);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn sdk_zip_plan_requires_versioned_entry_files() {
    let root = temp_dir("zip-sdk");
    let path = root.join("dist-portal-auth-sdk.zip");
    write_zip(
        &path,
        &[
            "dist-portal-auth-sdk/portal-auth-sdk.js",
            "dist-portal-auth-sdk/portal-auth-sdk.css",
            "dist-portal-auth-sdk/version.json",
            "dist-portal-auth-sdk/assets/left-panel.webp",
        ],
    );
    let plan = inspect_zip(&path, None, &packrunner::PORTAL_AUTH_SDK_FILES).unwrap();
    assert_eq!(plan.source_prefix, packrunner::PORTAL_AUTH_SDK_DIR);
    assert_eq!(plan.strip_components, 1);
    assert_eq!(plan.entries, 4);

    let incomplete = root.join("incomplete.zip");
    write_zip(
        &incomplete,
        &[
            "dist-portal-auth-sdk/portal-auth-sdk.js",
            "dist-portal-auth-sdk/portal-auth-sdk.css",
        ],
    );
    let error = inspect_zip(&incomplete, None, &packrunner::PORTAL_AUTH_SDK_FILES).unwrap_err();
    assert!(error.contains("version.json"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn target_project_must_match_the_release() {
    assert!(validate_target_project("computing", Some("computing")).is_ok());
    assert!(
        validate_target_project("computing", None)
            .unwrap_err()
            .contains("未绑定算力端")
    );
    assert!(
        validate_target_project("computing", Some("admin"))
            .unwrap_err()
            .contains("未绑定算力端")
    );

    assert!(validate_target_project("admin", None).is_ok());
    assert!(validate_target_project("admin", Some("admin")).is_ok());
    assert!(
        validate_target_project("admin", Some("computing"))
            .unwrap_err()
            .contains("不能用于管理端")
    );
    assert!(validate_target_project("portal", Some("portal")).is_ok());
    assert!(
        validate_target_project("portal", None)
            .unwrap_err()
            .contains("未绑定门户端")
    );
    assert!(
        validate_target_project("portal", Some("admin"))
            .unwrap_err()
            .contains("不能用于门户端")
    );
    assert!(
        validate_target_project("admin", Some("portal"))
            .unwrap_err()
            .contains("不能用于管理端")
    );
    assert!(
        validate_target_project("computing", Some("portal"))
            .unwrap_err()
            .contains("不能用于算力端")
    );
}

#[test]
fn computing_releases_ignore_a_legacy_admin_zip_prefix() {
    assert_eq!(requested_zip_prefix("computing", Some("dist/test")), None);
    assert_eq!(requested_zip_prefix("portal", Some("dist/test")), None);
    assert_eq!(
        requested_zip_prefix("admin", Some("dist/test")),
        Some("dist/test")
    );
}

#[test]
fn target_input_parses_and_validates_project_binding() {
    let root = temp_dir("target-project");
    let key = root.join("id_ed25519");
    fs::write(&key, b"test").unwrap();
    let make_input = |project_id: Option<&str>| TargetInput {
        id: Some("target-193-computing".into()),
        name: "193 算力端".into(),
        project_id: project_id.map(str::to_string),
        host: "10.10.48.193".into(),
        port: Some(25222),
        username: "root".into(),
        auth: "key".into(),
        private_key_path: Some(key.display().to_string()),
        remote_root: "/docker/site/model".into(),
        zip_prefix: Some("dist/test".into()),
        post_deploy_script: None,
        host_key_fingerprint: "SHA256:0123456789abcdef".into(),
        password: None,
        private_key_passphrase: None,
        clear_secret: None,
    };

    let target = target_from_input(&make_input(Some("computing")), true).unwrap();
    assert_eq!(target.project_id.as_deref(), Some("computing"));
    assert_eq!(target.zip_prefix, None);
    let legacy = target_from_input(&make_input(None), true).unwrap();
    assert_eq!(legacy.project_id, None);
    assert_eq!(legacy.zip_prefix.as_deref(), Some("dist/test"));
    let portal = target_from_input(&make_input(Some("portal")), true).unwrap();
    assert_eq!(portal.project_id.as_deref(), Some("portal"));
    assert_eq!(portal.zip_prefix, None);
    let error = target_from_input(&make_input(Some("other")), true).unwrap_err();
    assert!(error.contains("所属项目无效"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn duplicate_target_copies_connection_and_secret_for_computing() {
    let root = temp_dir("target-copy");
    let service = DeployService::new(root.clone(), root.join("packrunner"), None);
    let source = service
        .save_target(&json!({
            "name": "193 测试（管理端）",
            "projectId": "admin",
            "host": "10.10.48.193",
            "port": 25222,
            "username": "root",
            "auth": "password",
            "remoteRoot": "/docker/site/model-management",
            "zipPrefix": "dist/test",
            "hostKeyFingerprint": "SHA256:0123456789abcdef",
            "password": "not-a-real-secret",
        }))
        .unwrap();
    let source_id = source["id"].as_str().unwrap().to_string();
    let copy = service
        .duplicate_target(&json!({
            "sourceId": source_id,
            "name": "193 测试（算力端）",
            "projectId": "computing",
            "remoteRoot": "/docker/site/model",
            "zipPrefix": "dist/test",
        }))
        .unwrap();
    let copy_id = copy["id"].as_str().unwrap().to_string();
    assert_ne!(copy_id, source_id);
    assert_eq!(copy["projectId"], "computing");
    assert_eq!(copy["remoteRoot"], "/docker/site/model");
    assert_eq!(copy["zipPrefix"], Value::Null);
    assert_eq!(copy["host"], "10.10.48.193");
    assert_eq!(copy["hasSecret"], true);
    assert_eq!(
        service.read_secret(&copy_id).unwrap().password.as_deref(),
        Some("not-a-real-secret")
    );
    assert_eq!(service.read_targets().unwrap().len(), 2);
    let missing_remote = service.duplicate_target(&json!({
        "sourceId": source_id,
        "name": "193 测试（算力端缺目录）",
        "projectId": "computing",
    }));
    assert!(missing_remote.unwrap_err().contains("必须填写新的远端目录"));

    let portal_copy = service
        .duplicate_target(&json!({
            "sourceId": source_id,
            "name": "193 测试（门户端）",
            "projectId": "portal",
            "remoteRoot": "/docker/site/portal",
            "zipPrefix": "dist/test",
        }))
        .unwrap();
    let portal_copy_id = portal_copy["id"].as_str().unwrap().to_string();
    assert_eq!(portal_copy["projectId"], "portal");
    assert_eq!(portal_copy["remoteRoot"], "/docker/site/portal");
    assert_eq!(portal_copy["zipPrefix"], Value::Null);
    assert_eq!(
        service
            .read_secret(&portal_copy_id)
            .unwrap()
            .password
            .as_deref(),
        Some("not-a-real-secret")
    );
    let _ = fs::remove_dir_all(root);
}

#[test]
fn zip_plan_requires_prefix_when_multiple_apps_exist() {
    let root = temp_dir("zip-multi");
    let path = root.join("dist.zip");
    write_zip(
        &path,
        &[
            "dist/development/index.html",
            "dist/production/index.html",
            "dist/test/index.html",
        ],
    );
    let error = inspect_zip(&path, None, &["index.html"]).unwrap_err();
    assert!(error.contains("多个包含 index.html"));
    assert!(error.contains("dist/production"));

    let plan = inspect_zip(&path, Some("dist/production"), &["index.html"]).unwrap();
    assert_eq!(plan.strip_components, 2);
    assert_eq!(plan.source_prefix, "dist/production");
    assert_eq!(plan.entries, 1);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn zip_plan_rejects_invalid_or_missing_prefix() {
    let root = temp_dir("zip-prefix");
    let path = root.join("dist.zip");
    write_zip(&path, &["dist/production/index.html"]);
    assert!(inspect_zip(&path, Some("/dist"), &["index.html"]).is_err());
    assert!(inspect_zip(&path, Some("dist/../etc"), &["index.html"]).is_err());
    assert!(inspect_zip(&path, Some("dist/development"), &["index.html"]).is_err());
    inspect_zip(&path, Some("dist/production"), &["index.html"]).unwrap();
    let _ = fs::remove_dir_all(root);
}

#[test]
fn zip_plan_rejects_unsafe_paths() {
    let root = temp_dir("zip-unsafe");
    let path = root.join("dist.zip");
    write_zip(&path, &["dist/../index.html"]);
    let error = inspect_zip(&path, None, &["index.html"]).unwrap_err();
    assert!(error.contains("不安全路径"));
    let _ = fs::remove_dir_all(root);
}

#[test]
fn zip_plan_rejects_symlink_entries() {
    let root = temp_dir("zip-symlink");
    let path = root.join("dist.zip");
    let file = fs::File::create(&path).unwrap();
    let mut writer = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default();
    writer
        .add_symlink("dist/index.html", "/etc/passwd", options)
        .unwrap();
    writer.finish().unwrap();
    let error = inspect_zip(&path, None, &["index.html"]).unwrap_err();
    assert!(error.contains("符号链接"));
    let _ = fs::remove_dir_all(root);
}

fn computing_target() -> DeployTarget {
    DeployTarget {
        id: "target-computing".into(),
        name: "算力端 193".into(),
        project_id: Some("computing".into()),
        host: "10.10.48.193".into(),
        port: 25222,
        username: "root".into(),
        auth: "password".into(),
        private_key_path: None,
        remote_root: "/docker/site/model".into(),
        zip_prefix: None,
        post_deploy_script: None,
        host_key_fingerprint: "SHA256:0123456789abcdef".into(),
        created_ms: 1,
        updated_ms: 1,
    }
}

fn portal_target() -> DeployTarget {
    DeployTarget {
        id: "target-portal".into(),
        name: "门户端 193".into(),
        project_id: Some("portal".into()),
        host: "10.10.48.193".into(),
        port: 25222,
        username: "root".into(),
        auth: "password".into(),
        private_key_path: None,
        remote_root: "/docker/site/portal".into(),
        zip_prefix: None,
        post_deploy_script: None,
        host_key_fingerprint: "SHA256:0123456789abcdef".into(),
        created_ms: 1,
        updated_ms: 1,
    }
}

fn dual_plans(root: &Path) -> Vec<ArtifactPlan> {
    let main_zip = root.join("dist.zip");
    let sdk_zip = root.join("dist-portal-auth-sdk.zip");
    write_zip_files(
        &main_zip,
        &[
            ("dist/index.html", b"new-main"),
            ("dist/static/index-new.js", b"new-main-js"),
            ("dist/static/css/index-new.css", b"new-main-css"),
        ],
    );
    write_zip_files(
        &sdk_zip,
        &[
            ("dist-portal-auth-sdk/portal-auth-sdk.js", b"new-sdk-js"),
            ("dist-portal-auth-sdk/portal-auth-sdk.css", b"new-sdk-css"),
            ("dist-portal-auth-sdk/version.json", b"new-sdk-version"),
            (
                "dist-portal-auth-sdk/assets/left-panel.webp",
                b"new-sdk-image",
            ),
        ],
    );
    vec![
        ArtifactPlan::new(
            "主站包",
            &main_zip,
            None,
            vec!["index.html"],
            RemotePlan::new("/docker/site/model").unwrap(),
        )
        .unwrap(),
        ArtifactPlan::new(
            "SDK 包",
            &sdk_zip,
            None,
            packrunner::PORTAL_AUTH_SDK_FILES.to_vec(),
            RemotePlan::sibling("/docker/site/model", "portal-auth-sdk").unwrap(),
        )
        .unwrap(),
    ]
}

fn seed_existing_release(fake: &FakeRemote) {
    fake.ensure_dir("/docker/site");
    fake.ensure_dir("/docker/site/model");
    fake.ensure_dir("/docker/site/portal-auth-sdk");
    fake.put_file("/docker/site/model/index.html", b"old-main");
    fake.put_file("/docker/site/model/static/old.js", b"old-asset");
    fake.put_file(
        "/docker/site/portal-auth-sdk/portal-auth-sdk.js",
        b"old-sdk-js",
    );
    fake.put_file(
        "/docker/site/portal-auth-sdk/version.json",
        b"old-sdk-version",
    );
}

#[tokio::test]
async fn deploy_requires_existing_target_directories() {
    let root = temp_dir("sim-missing-root");
    let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
    let target = computing_target();
    let plans = dual_plans(&root);
    let fake = FakeRemote::new();
    fake.ensure_dir("/docker/site");
    let error = service
        .deploy_remote(
            &fake,
            &target,
            &plans,
            "deploy-missing",
            &CancellationToken::new(),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
    assert!(error.contains("远端目录不存在"));
    assert!(!fake.has("/docker/site/model"));
    assert!(!fake.has("/docker/backups"));
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
async fn portal_deploy_strips_the_flat_dist_wrapper_and_commits_index_last() {
    let root = temp_dir("sim-portal");
    let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
    let target = portal_target();
    let main_zip = root.join("dist.zip");
    write_zip_files(
        &main_zip,
        &[
            ("dist/index.html", b"new-portal"),
            ("dist/assets/app-new.js", b"new-portal-js"),
            ("dist/logo.png", b"new-portal-logo"),
        ],
    );
    let plans = vec![ArtifactPlan::new(
        "主站包",
        &main_zip,
        requested_zip_prefix("portal", target.zip_prefix.as_deref()),
        vec!["index.html"],
        RemotePlan::new(&target.remote_root).unwrap(),
    )
    .unwrap()];
    let fake = FakeRemote::new();
    fake.ensure_dir("/docker/site/portal");
    fake.put_file("/docker/site/portal/index.html", b"old-portal");
    let mut log = Vec::new();

    let success = service
        .deploy_remote(
            &fake,
            &target,
            &plans,
            "deploy-portal",
            &CancellationToken::new(),
            &mut log,
        )
        .await
        .unwrap();
    assert!(success.sdk.is_none());
    assert_eq!(
        fake.file("/docker/site/portal/index.html"),
        Some(b"new-portal".to_vec())
    );
    assert_eq!(
        fake.file("/docker/site/portal/assets/app-new.js"),
        Some(b"new-portal-js".to_vec())
    );
    assert_eq!(
        fake.file("/docker/site/portal/logo.png"),
        Some(b"new-portal-logo".to_vec())
    );
    assert!(!fake.has("/docker/site/portal/dist"));
    assert!(fake.paths_stay_under_roots(&["/docker/site/portal"]));
    let uploaded = fake.uploaded.lock().unwrap().clone();
    assert_eq!(uploaded.last().map(String::as_str), Some("/docker/site/portal/index.html"));
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
async fn dual_package_deploy_writes_only_target_files() {
    let root = temp_dir("sim-ok");
    let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
    let target = computing_target();
    let plans = dual_plans(&root);
    let fake = FakeRemote::new();
    seed_existing_release(&fake);
    let mut log = Vec::new();

    let success = service
        .deploy_remote(
            &fake,
            &target,
            &plans,
            "deploy-1",
            &CancellationToken::new(),
            &mut log,
        )
        .await
        .unwrap();
    assert!(success.sdk.is_some());
    assert_eq!(
        fake.file("/docker/site/model/index.html"),
        Some(b"new-main".to_vec())
    );
    assert_eq!(
        fake.file("/docker/site/model/static/index-new.js"),
        Some(b"new-main-js".to_vec())
    );
    assert_eq!(
        fake.file("/docker/site/portal-auth-sdk/portal-auth-sdk.js"),
        Some(b"new-sdk-js".to_vec())
    );
    assert_eq!(
        fake.file("/docker/site/portal-auth-sdk/assets/left-panel.webp"),
        Some(b"new-sdk-image".to_vec())
    );
    assert!(fake.paths_stay_under_roots(&["/docker/site/model", "/docker/site/portal-auth-sdk"]));
    assert!(!fake.has("/docker/backups"));
    assert!(!fake.has("/docker/backups/wensu"));
    let dirs = fake.dirs.lock().unwrap().clone();
    assert!(!dirs.iter().any(|dir| dir.contains(".wensu")));
    let uploaded = fake.uploaded.lock().unwrap().clone();
    let pos = |needle: &str| {
        uploaded
            .iter()
            .position(|path| path.ends_with(needle))
            .unwrap()
    };
    assert!(pos("/index.html") > pos("/static/index-new.js"));
    assert!(pos("/version.json") > pos("/portal-auth-sdk.js"));
    assert!(pos("/version.json") > pos("/portal-auth-sdk.css"));
    assert!(pos("/index.html") > pos("/version.json"));
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
async fn deploy_stops_before_commit_when_asset_upload_fails() {
    let root = temp_dir("sim-upload-fail");
    let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
    let target = computing_target();
    let plans = dual_plans(&root);
    let fake = FakeRemote::new();
    seed_existing_release(&fake);
    FakeRemote::set_failure(&fake.fail_upload, "portal-auth-sdk.js");
    let error = service
        .deploy_remote(
            &fake,
            &target,
            &plans,
            "deploy-upload-fail",
            &CancellationToken::new(),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
    assert!(error.contains("模拟上传失败"));
    assert_eq!(
        fake.file("/docker/site/model/index.html"),
        Some(b"old-main".to_vec())
    );
    assert_eq!(
        fake.file("/docker/site/portal-auth-sdk/version.json"),
        Some(b"old-sdk-version".to_vec())
    );
    assert!(!fake.has("/docker/backups"));
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
async fn deploy_detects_corrupted_asset_before_commit() {
    let root = temp_dir("sim-verify-fail");
    let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
    let target = computing_target();
    let plans = dual_plans(&root);
    let fake = FakeRemote::new();
    seed_existing_release(&fake);
    FakeRemote::set_failure(&fake.fail_verify, "static/index-new.js");
    let error = service
        .deploy_remote(
            &fake,
            &target,
            &plans,
            "deploy-verify-fail",
            &CancellationToken::new(),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
    assert!(error.contains("SHA256 不一致"));
    assert_eq!(
        fake.file("/docker/site/model/index.html"),
        Some(b"old-main".to_vec())
    );
    assert!(!fake.has("/docker/backups"));
    let _ = fs::remove_dir_all(root);
}

#[tokio::test]
async fn deploy_reports_post_script_failure_without_creating_backups() {
    let root = temp_dir("sim-script-fail");
    let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
    let mut target = computing_target();
    target.post_deploy_script = Some("restart.sh".into());
    let plans = dual_plans(&root);
    let fake = FakeRemote::new();
    seed_existing_release(&fake);
    FakeRemote::set_failure(&fake.fail_shell_contains, "restart.sh");
    let error = service
        .deploy_remote(
            &fake,
            &target,
            &plans,
            "deploy-script-fail",
            &CancellationToken::new(),
            &mut Vec::new(),
        )
        .await
        .unwrap_err();
    assert!(error.contains("发布后脚本失败"));
    assert!(!fake.has("/docker/backups"));
    assert!(fake.paths_stay_under_roots(&["/docker/site/model", "/docker/site/portal-auth-sdk"]));
    let _ = fs::remove_dir_all(root);
}

#[cfg(windows)]
#[test]
fn dpapi_round_trips_credentials() {
    let plain = br#"{"password":"not-a-real-secret"}"#;
    let encrypted = protect_secret(plain).unwrap();
    assert_ne!(encrypted, plain);
    assert_eq!(unprotect_secret(&encrypted).unwrap(), plain);
}

#[tokio::test]
#[ignore = "network smoke test: requires SSH access to github.com:22"]
async fn network_smoke_probe_public_host_key() {
    let root = temp_dir("probe-network");
    let key = root.join("id_ed25519");
    fs::write(&key, b"not a real key; probe does not authenticate").unwrap();
    let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
    let value = service
        .probe(&json!({
            "name": "github",
            "host": "github.com",
            "port": 22,
            "username": "git",
            "auth": "key",
            "privateKeyPath": key.display().to_string(),
            "remoteRoot": "/tmp/wensu-probe",
        }))
        .await
        .unwrap();
    let fingerprint = value
        .get("hostKeyFingerprint")
        .and_then(Value::as_str)
        .unwrap_or_default();
    assert!(fingerprint.starts_with("SHA256:"));
    assert!(
        value
            .get("hostKeyAlgorithm")
            .and_then(Value::as_str)
            .is_some()
    );
    let _ = fs::remove_dir_all(root);
}

fn production_target_for(project_id: &str, port: u16) -> DeployTarget {
    DeployTarget {
        id: format!("prod-{project_id}-{port}"),
        name: format!("{project_id} {port}"),
        project_id: Some(project_id.into()),
        host: PRODUCTION_HOST.into(),
        port,
        username: "root".into(),
        auth: "password".into(),
        private_key_path: None,
        remote_root: production_remote_root(project_id).unwrap().into(),
        zip_prefix: None,
        post_deploy_script: None,
        host_key_fingerprint: "SHA256:offline-test-fingerprint".into(),
        created_ms: 1,
        updated_ms: 1,
    }
}

fn production_targets() -> Vec<DeployTarget> {
    PRODUCTION_PROJECTS
        .iter()
        .flat_map(|project_id| {
            PRODUCTION_PORTS
                .iter()
                .map(move |port| production_target_for(project_id, *port))
        })
        .collect()
}

fn original_gate_json(port: u16) -> Vec<u8> {
    format!(
        r#"{{
  "_doc": "keep-doc-{port}",
  "extraTop": {{"keep": "top-{port}"}},
  "page": {{
    "documentTitle": "Old Document {port}",
    "title": "Old Title {port}",
    "greeting": "Hello {port}",
    "noticeText": "Notice {port}",
    "theme": "keep-theme-{port}",
    "schedule": {{
      "startTime": "2026-01-01 00:00",
      "endTime": "2026-01-02 00:00",
      "timezone": "Asia/Shanghai"
    }}
  }}
}}"#
    )
    .into_bytes()
}

fn valid_gate_payload() -> Value {
    json!({
        "page": {
            "documentTitle": "New Document",
            "title": "New Title",
            "greeting": "New Greeting",
            "noticeText": "New Notice",
            "schedule": {
                "startTime": "2026-02-01 08:00",
                "endTime": "2026-02-02 20:00"
            }
        }
    })
}

fn remote_with_gate(port: u16, enabled: Option<&[u8]>) -> FakeRemote {
    let fake = FakeRemote::new();
    fake.put_file(GATE_JSON_PATH, &original_gate_json(port));
    if let Some(bytes) = enabled {
        fake.put_file(GATE_ENABLED_PATH, bytes);
    }
    fake.take_ops();
    fake
}

type GateFuture = Pin<Box<dyn Future<Output = Result<GateRemoteResult, String>> + Send>>;

fn gate_runner(
    first: Arc<FakeRemote>,
    second: Arc<FakeRemote>,
) -> impl FnMut(u16, GateRemoteOp) -> GateFuture {
    move |port, operation| {
        let fake = if port == PRODUCTION_PORTS[0] {
            first.clone()
        } else {
            second.clone()
        };
        Box::pin(async move { apply_gate_operation(&*fake, operation).await })
    }
}

struct GateWorld {
    root: PathBuf,
    service: DeployService,
    first: Arc<FakeRemote>,
    second: Arc<FakeRemote>,
}

impl Drop for GateWorld {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

impl GateWorld {
    fn new(label: &str, enabled_20122: Option<&[u8]>, enabled_20222: Option<&[u8]>) -> Self {
        let root = temp_dir(label);
        let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
        let targets = production_targets();
        service.write_targets(&targets).unwrap();
        for target in &targets {
            service
                .write_secret(
                    &target.id,
                    &DeploySecret {
                        password: Some("fake-test-password".into()),
                        passphrase: None,
                    },
                )
                .unwrap();
        }
        let first = Arc::new(remote_with_gate(20122, enabled_20122));
        let second = Arc::new(remote_with_gate(20222, enabled_20222));
        Self {
            root,
            service,
            first,
            second,
        }
    }

    fn both_enabled(label: &str) -> Self {
        Self::new(label, Some(b"enabled\n"), Some(b"enabled\r\n"))
    }

    fn runner(&self) -> impl FnMut(u16, GateRemoteOp) -> GateFuture {
        gate_runner(self.first.clone(), self.second.clone())
    }

    fn state(&self) -> ProductionReleaseState {
        self.service.read_production_state().unwrap()
    }

    async fn open_gate(&self) -> ProductionReleaseState {
        self.service
            .production_gate_prepare_with(self.runner())
            .await
            .unwrap();
        self.service
            .production_gate_save_with(
                &json!({ "gateJson": valid_gate_payload() }),
                self.runner(),
            )
            .await
            .unwrap();
        serde_json::from_value(
            self.service
                .production_gate_open_with(self.runner())
                .await
                .unwrap(),
        )
        .unwrap()
    }
}

fn fake_artifacts(
    project_id: &str,
    state_root: &Path,
) -> Result<packrunner::DeployArtifacts, String> {
    let dir = state_root.join("fake-artifacts").join(project_id);
    fs::create_dir_all(&dir).map_err(|error| format!("创建测试产物目录失败：{error}"))?;
    let main_zip = dir.join("dist.zip");
    fs::write(&main_zip, format!("fake-{project_id}-main"))
        .map_err(|error| format!("写入测试主包失败：{error}"))?;
    Ok(packrunner::DeployArtifacts {
        project_name: format!("fake-{project_id}"),
        main_zip,
        sdk_zip: None,
    })
}

#[test]
fn artifact_snapshot_freezes_bytes_and_cleans_up_on_drop() {
    let root = temp_dir("snapshot-freeze");
    let source_dir = root.join("packrunner");
    fs::create_dir_all(&source_dir).unwrap();
    let source_main = source_dir.join("dist.zip");
    fs::write(&source_main, b"main-version-one").unwrap();
    let source_sdk = source_dir.join("dist-portal-auth-sdk.zip");
    fs::write(&source_sdk, b"sdk-version-one").unwrap();
    let source = packrunner::DeployArtifacts {
        project_name: "算力端".into(),
        main_zip: source_main.clone(),
        sdk_zip: Some(source_sdk.clone()),
    };

    let snapshot = ArtifactSnapshot::create(&root.join("deploy"), &source).unwrap();
    let artifacts = snapshot.artifacts();
    let snapshot_dir = artifacts.main_zip.parent().unwrap().to_path_buf();
    assert_ne!(artifacts.main_zip, source_main);
    assert!(snapshot_dir.starts_with(root.join("deploy").join("snapshots")));

    fs::write(&source_main, b"main-version-two").unwrap();
    fs::write(&source_sdk, b"sdk-version-two").unwrap();
    assert_eq!(fs::read(&artifacts.main_zip).unwrap(), b"main-version-one");
    assert_eq!(
        fs::read(artifacts.sdk_zip.as_ref().unwrap()).unwrap(),
        b"sdk-version-one"
    );

    drop(snapshot);
    assert!(!snapshot_dir.exists());
    let _ = fs::remove_dir_all(&root);
}

#[tokio::test]
async fn production_run_freezes_one_snapshot_per_project_for_both_ports() {
    let world = GateWorld::both_enabled("prod-snapshot");
    world.open_gate().await;
    let source = world
        .service
        .pack_root
        .join("fake-artifacts/admin/dist.zip");
    let mut seen_paths: Vec<PathBuf> = Vec::new();
    let mut seen_bytes: Vec<Vec<u8>> = Vec::new();
    world
        .service
        .production_run_with(
            &json!({ "projectIds": ["admin"] }),
            Some("req-snapshot".into()),
            false,
            fake_artifacts,
            |job, _request_id, _token| {
                let path = job.artifacts.main_zip.clone();
                seen_bytes.push(fs::read(&path).unwrap());
                seen_paths.push(path);
                if job.target.port == 20122 {
                    // Simulate a later build overwriting the fixed source ZIP
                    // while the first port is still uploading.
                    fs::write(&source, b"newer-build").unwrap();
                }
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap();

    assert_eq!(seen_paths.len(), 2);
    assert_eq!(seen_paths[0], seen_paths[1]);
    assert!(seen_paths[0].starts_with(world.service.root.join("snapshots")));
    assert_eq!(seen_bytes[0], b"fake-admin-main");
    assert_eq!(seen_bytes[1], b"fake-admin-main");
    assert_eq!(fs::read(&source).unwrap(), b"newer-build");
    assert!(!seen_paths[0].parent().unwrap().exists());
    let _ = fs::remove_dir_all(&world.root);
}

fn step_outcome(project_id: &str, port: u16) -> ProductionStepOutcome {
    ProductionStepOutcome {
        sha256: format!("sha-{project_id}-{port}"),
        sdk_sha256: format!("sdk-{project_id}-{port}"),
    }
}

#[tokio::test]
async fn production_gate_prepare_backs_up_and_closes_both_ports_in_order() {
    let world = GateWorld::both_enabled("prod-prepare");
    let error = world
        .service
        .production_gate_open_with(world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("请先保存完整的门禁信息"));

    let value = world
        .service
        .production_gate_prepare_with(world.runner())
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    assert_eq!(state.phase, "editing");
    assert!(state.gate_prepared);
    assert!(state.gate_closed);
    assert!(!state.gate_open);
    assert!(!state.gate_saved);
    assert!(!state.session_id.is_empty());
    assert_eq!(
        state.gate_json,
        serde_json::from_slice::<Value>(&original_gate_json(20122)).unwrap()
    );
    assert_eq!(state.selected_projects, vec!["admin", "computing", "portal"]);

    let backup = PathBuf::from(&state.gate_backup_dir);
    assert_eq!(
        fs::read(backup.join("20122/release-gate.json")).unwrap(),
        original_gate_json(20122)
    );
    assert_eq!(
        fs::read(backup.join("20122/enabled.bin")).unwrap(),
        b"enabled\n"
    );
    assert_eq!(
        fs::read(backup.join("20222/release-gate.json")).unwrap(),
        original_gate_json(20222)
    );
    assert_eq!(
        fs::read(backup.join("20222/enabled.bin")).unwrap(),
        b"enabled\r\n"
    );

    let first_ops = world.first.take_ops();
    assert_eq!(
        first_ops,
        vec![
            format!("read {GATE_JSON_PATH}"),
            format!("read {GATE_ENABLED_PATH}"),
            format!("remove {GATE_ENABLED_PATH}"),
        ]
    );
    let second_ops = world.second.take_ops();
    assert_eq!(
        second_ops,
        vec![
            format!("read {GATE_JSON_PATH}"),
            format!("read {GATE_ENABLED_PATH}"),
            format!("remove {GATE_ENABLED_PATH}"),
        ]
    );
    assert!(!world.first.has(GATE_ENABLED_PATH));
    assert!(!world.second.has(GATE_ENABLED_PATH));
    assert_eq!(
        world.first.file(GATE_JSON_PATH).unwrap(),
        original_gate_json(20122)
    );
    assert_eq!(
        world.second.file(GATE_JSON_PATH).unwrap(),
        original_gate_json(20222)
    );

    let error = world
        .service
        .production_gate_prepare_with(world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("尚未结束"));
}

#[tokio::test]
async fn production_gate_prepare_rolls_back_first_port_when_second_close_fails() {
    let world = GateWorld::both_enabled("prod-prepare-rollback");
    FakeRemote::set_failure(&world.second.fail_remove_contains, GATE_ENABLED_PATH);
    let error = world
        .service
        .production_gate_prepare_with(world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("关闭 20222 门禁失败"));
    assert_eq!(world.state().phase, "idle");
    assert!(world.first.has(GATE_ENABLED_PATH));
    assert_eq!(world.first.file(GATE_ENABLED_PATH).unwrap(), b"enabled\n");
    assert!(world.second.has(GATE_ENABLED_PATH));
    assert_eq!(
        world.first.file(GATE_JSON_PATH).unwrap(),
        original_gate_json(20122)
    );
}

#[tokio::test]
async fn production_gate_save_merges_only_six_fields_and_preserves_unknown_fields() {
    let world = GateWorld::both_enabled("prod-save-merge");
    world
        .service
        .production_gate_prepare_with(world.runner())
        .await
        .unwrap();
    let mut submitted = valid_gate_payload();
    submitted["unexpectedTop"] = json!("must-not-be-written");
    submitted["page"]["theme"] = json!("must-not-override");
    submitted["page"]["unknownField"] = json!("must-not-be-written");
    submitted["page"]["schedule"]["timezone"] = json!("UTC");
    submitted["page"]["schedule"]["extra"] = json!(true);
    let value = world
        .service
        .production_gate_save_with(&json!({ "gateJson": submitted }), world.runner())
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    assert_eq!(state.phase, "gate-ready");
    assert!(state.gate_valid);
    assert!(state.gate_saved);
    assert!(state.gate_closed);
    assert!(!state.gate_open);
    assert!(!world.first.has(GATE_ENABLED_PATH));
    assert!(!world.second.has(GATE_ENABLED_PATH));

    for (port, fake) in [(20122, &world.first), (20222, &world.second)] {
        let stored: Value = serde_json::from_slice(&fake.file(GATE_JSON_PATH).unwrap()).unwrap();
        assert_eq!(stored["_doc"], format!("keep-doc-{port}"));
        assert_eq!(stored["extraTop"]["keep"], format!("top-{port}"));
        assert!(stored.get("unexpectedTop").is_none());
        assert_eq!(stored["page"]["theme"], format!("keep-theme-{port}"));
        assert!(stored["page"].get("unknownField").is_none());
        assert_eq!(stored["page"]["schedule"]["timezone"], "Asia/Shanghai");
        assert!(stored["page"]["schedule"].get("extra").is_none());
        assert_eq!(stored["page"]["documentTitle"], "New Document");
        assert_eq!(stored["page"]["title"], "New Title");
        assert_eq!(stored["page"]["greeting"], "New Greeting");
        assert_eq!(stored["page"]["noticeText"], "New Notice");
        assert_eq!(stored["page"]["schedule"]["startTime"], "2026-02-01 08:00");
        assert_eq!(stored["page"]["schedule"]["endTime"], "2026-02-02 20:00");
    }

    let restored = world.state();
    assert_eq!(restored.gate_json["page"]["noticeText"], "New Notice");
    assert!(restored
        .logs
        .iter()
        .any(|line| line.contains("必填字段完整")));
}

#[tokio::test]
async fn production_gate_save_rejects_incomplete_and_open_is_blocked() {
    let world = GateWorld::both_enabled("prod-save-incomplete");
    world
        .service
        .production_gate_prepare_with(world.runner())
        .await
        .unwrap();

    let error = world
        .service
        .production_gate_open_with(world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("请先保存完整的门禁信息"));

    let mut incomplete = valid_gate_payload();
    incomplete["page"].as_object_mut().unwrap().remove("noticeText");
    incomplete["page"]["greeting"] = json!("   ");
    let value = world
        .service
        .production_gate_save_with(&json!({ "gateJson": incomplete }), world.runner())
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    assert_eq!(state.phase, "editing");
    assert!(!state.gate_valid);
    assert!(state.gate_saved);
    assert_eq!(state.gate_json["page"]["noticeText"], "");
    assert_eq!(state.gate_json["page"]["greeting"], "   ");
    let stored: Value =
        serde_json::from_slice(&world.second.file(GATE_JSON_PATH).unwrap()).unwrap();
    assert_eq!(stored["page"]["noticeText"], "");
    assert_eq!(stored["page"]["title"], "New Title");

    let error = world
        .service
        .production_gate_open_with(world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("必填字段尚未完整"));
    assert!(!world.first.has(GATE_ENABLED_PATH));
    assert!(!world.second.has(GATE_ENABLED_PATH));
    let state = world.state();
    assert_eq!(state.phase, "editing");
    assert!(!state.gate_open);
    assert!(state.logs.iter().any(|line| line.contains("不能开启门禁")));
}

#[tokio::test]
async fn production_gate_save_rolls_back_first_port_when_second_write_fails() {
    let world = GateWorld::both_enabled("prod-save-rollback");
    world
        .service
        .production_gate_prepare_with(world.runner())
        .await
        .unwrap();
    FakeRemote::set_failure(&world.second.fail_write_contains, GATE_JSON_PATH);
    let error = world
        .service
        .production_gate_save_with(&json!({ "gateJson": valid_gate_payload() }), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("保存 20222 门禁 JSON 失败"));
    assert_eq!(
        world.first.file(GATE_JSON_PATH).unwrap(),
        original_gate_json(20122)
    );
    assert_eq!(
        world.second.file(GATE_JSON_PATH).unwrap(),
        original_gate_json(20222)
    );
    assert!(!world.first.has(GATE_ENABLED_PATH));
    assert!(!world.second.has(GATE_ENABLED_PATH));
    let state = world.state();
    assert_eq!(state.phase, "editing");
    assert!(!state.gate_saved);
    assert!(!state.gate_open);
}

#[tokio::test]
async fn production_gate_open_rolls_back_first_port_and_can_retry() {
    let world = GateWorld::both_enabled("prod-open-rollback");
    world
        .service
        .production_gate_prepare_with(world.runner())
        .await
        .unwrap();
    world
        .service
        .production_gate_save_with(&json!({ "gateJson": valid_gate_payload() }), world.runner())
        .await
        .unwrap();
    FakeRemote::set_failure(&world.second.fail_write_contains, GATE_ENABLED_PATH);
    let error = world
        .service
        .production_gate_open_with(world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("开启 20222 门禁失败"));
    assert!(!world.first.has(GATE_ENABLED_PATH));
    assert!(!world.second.has(GATE_ENABLED_PATH));
    let state = world.state();
    assert_eq!(state.phase, "gate-ready");
    assert!(!state.gate_open);
    assert!(state.gate_closed);

    let value = world
        .service
        .production_gate_open_with(world.runner())
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    assert_eq!(state.phase, "gate-open");
    assert!(state.gate_open);
    assert!(!state.gate_closed);
    assert_eq!(world.first.file(GATE_ENABLED_PATH).unwrap(), GATE_OPEN_BYTES);
    assert_eq!(
        world.second.file(GATE_ENABLED_PATH).unwrap(),
        GATE_OPEN_BYTES
    );
    let error = world
        .service
        .production_gate_open_with(world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("门禁已经开启"));
    let error = world
        .service
        .production_gate_save_with(&json!({ "gateJson": valid_gate_payload() }), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("门禁仍处于开启状态"));
}

#[tokio::test]
async fn production_gate_restore_requires_confirmation_and_restores_original_state() {
    let world = GateWorld::new("prod-restore", Some(b"enabled\n"), None);
    world.open_gate().await;
    assert!(world.first.has(GATE_ENABLED_PATH));
    assert!(world.second.has(GATE_ENABLED_PATH));

    let error = world
        .service
        .production_gate_restore_with(&json!({}), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("confirm=true"));
    assert!(world.first.has(GATE_ENABLED_PATH));
    assert!(world.second.has(GATE_ENABLED_PATH));

    let value = world
        .service
        .production_gate_restore_with(&json!({ "confirm": true }), world.runner())
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    assert_eq!(state.phase, "restored");
    assert!(!state.gate_prepared);
    assert!(!state.gate_closed);
    assert!(!state.gate_saved);
    assert!(!state.gate_valid);
    assert!(!state.gate_open);
    assert!(state.selected_projects.is_empty());
    assert!(state.attempted_projects.is_empty());
    assert!(state.steps.iter().all(|step| step.status == "pending"));
    assert_eq!(
        world.first.file(GATE_JSON_PATH).unwrap(),
        original_gate_json(20122)
    );
    assert_eq!(world.first.file(GATE_ENABLED_PATH).unwrap(), b"enabled\n");
    assert_eq!(
        world.second.file(GATE_JSON_PATH).unwrap(),
        original_gate_json(20222)
    );
    assert!(!world.second.has(GATE_ENABLED_PATH));

    let error = world
        .service
        .production_gate_restore_with(&json!({ "confirm": true }), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("没有可恢复的门禁备份"));
    let error = world
        .service
        .production_gate_save_with(&json!({ "gateJson": valid_gate_payload() }), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("请先准备门禁"));
}

#[tokio::test]
async fn production_run_executes_selected_projects_and_ports_in_fixed_order() {
    let world = GateWorld::both_enabled("prod-run-order");
    world.open_gate().await;
    let mut calls: Vec<(String, u16, String, String, String)> = Vec::new();
    let value = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["portal", "admin", "computing", "admin"] }),
            Some("req-order".into()),
            false,
            fake_artifacts,
            |job, request_id, _token| {
                calls.push((
                    job.project_id.clone(),
                    job.target.port,
                    job.target.remote_root.clone(),
                    request_id,
                    job.secret.password.unwrap_or_default(),
                ));
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((
                    Ok(outcome),
                    vec![format!("step {} {}", job.project_id, job.target.port)],
                ))
            },
        )
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    let expected: Vec<(String, u16, String, String, String)> = vec![
        (
            "admin".into(),
            20122,
            "/docker/site/model-management".into(),
            "req-order".into(),
            "fake-test-password".into(),
        ),
        (
            "admin".into(),
            20222,
            "/docker/site/model-management".into(),
            "req-order".into(),
            "fake-test-password".into(),
        ),
        (
            "computing".into(),
            20122,
            "/docker/site/model".into(),
            "req-order".into(),
            "fake-test-password".into(),
        ),
        (
            "computing".into(),
            20222,
            "/docker/site/model".into(),
            "req-order".into(),
            "fake-test-password".into(),
        ),
        (
            "portal".into(),
            20122,
            "/docker/site/portal".into(),
            "req-order".into(),
            "fake-test-password".into(),
        ),
        (
            "portal".into(),
            20222,
            "/docker/site/portal".into(),
            "req-order".into(),
            "fake-test-password".into(),
        ),
    ];
    assert_eq!(calls, expected);
    assert_eq!(state.phase, "waiting-confirm");
    assert_eq!(state.selected_projects, vec!["admin", "computing", "portal"]);
    assert_eq!(state.attempted_projects, vec!["admin", "computing", "portal"]);
    assert!(state.active_request_id.is_empty());
    assert!(state.last_error.is_empty());
    assert_eq!(state.steps.len(), 6);
    for step in &state.steps {
        assert_eq!(step.status, "success");
        assert_eq!(
            step.sha256,
            format!("sha-{}-{}", step.project_id, step.port)
        );
        assert_eq!(
            step.sdk_sha256,
            format!("sdk-{}-{}", step.project_id, step.port)
        );
        assert!(step.started_ms.is_some());
        assert!(step.finished_ms.is_some());
        assert!(step.error.is_empty());
    }
    assert!(state.gate_open);
    assert!(world.first.has(GATE_ENABLED_PATH));
    assert!(world.second.has(GATE_ENABLED_PATH));

    let error = world
        .service
        .production_confirm_unlock_with(&json!({}), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("confirm=true"));
    assert!(world.first.has(GATE_ENABLED_PATH));
    assert!(world.second.has(GATE_ENABLED_PATH));
}

#[tokio::test]
async fn production_run_supports_partial_release_and_local_resend() {
    let world = GateWorld::both_enabled("prod-run-partial");
    world.open_gate().await;

    let mut calls: Vec<(String, u16)> = Vec::new();
    let value = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["admin"] }),
            Some("req-partial".into()),
            false,
            fake_artifacts,
            |job, _request_id, _token| {
                calls.push((job.project_id.clone(), job.target.port));
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    assert_eq!(
        calls,
        vec![("admin".into(), 20122), ("admin".into(), 20222)]
    );
    assert_eq!(state.phase, "waiting-confirm");
    assert_eq!(state.selected_projects, vec!["admin"]);
    assert_eq!(state.attempted_projects, vec!["admin"]);
    let admin_sha = state
        .steps
        .iter()
        .find(|step| step.project_id == "admin" && step.port == 20122)
        .unwrap()
        .sha256
        .clone();
    for step in &state.steps {
        if step.project_id != "admin" {
            assert_eq!(step.status, "pending");
        }
    }

    calls.clear();
    let value = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["portal", "computing"] }),
            Some("req-resend-1".into()),
            true,
            fake_artifacts,
            |job, _request_id, _token| {
                calls.push((job.project_id.clone(), job.target.port));
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    assert_eq!(
        calls,
        vec![
            ("computing".into(), 20122),
            ("computing".into(), 20222),
            ("portal".into(), 20122),
            ("portal".into(), 20222),
        ]
    );
    assert_eq!(state.phase, "waiting-confirm");
    assert_eq!(state.attempted_projects, vec!["admin", "computing", "portal"]);
    let admin_after = state
        .steps
        .iter()
        .find(|step| step.project_id == "admin" && step.port == 20122)
        .unwrap();
    assert_eq!(admin_after.sha256, admin_sha);
    let old_computing_sha = state
        .steps
        .iter()
        .find(|step| step.project_id == "computing" && step.port == 20122)
        .unwrap()
        .sha256
        .clone();

    calls.clear();
    let error = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["computing"] }),
            Some("req-resend-2".into()),
            true,
            fake_artifacts,
            |job, _request_id, _token| {
                calls.push((job.project_id.clone(), job.target.port));
                if job.target.port == 20222 {
                    std::future::ready((Err("模拟局部重发失败".into()), Vec::new()))
                } else {
                    let outcome = ProductionStepOutcome {
                        sha256: "sha-computing-retry".into(),
                        sdk_sha256: "sdk-computing-retry".into(),
                    };
                    std::future::ready((Ok(outcome), Vec::new()))
                }
            },
        )
        .await
        .unwrap_err();
    assert_eq!(error, "模拟局部重发失败");
    assert_eq!(
        calls,
        vec![("computing".into(), 20122), ("computing".into(), 20222)]
    );
    let state = world.state();
    assert_eq!(state.phase, "failed");
    assert!(state.gate_open);
    assert!(state.last_error.contains("模拟局部重发失败"));
    let computing_20122 = state
        .steps
        .iter()
        .find(|step| step.project_id == "computing" && step.port == 20122)
        .unwrap();
    assert_eq!(computing_20122.status, "success");
    assert_eq!(computing_20122.sha256, "sha-computing-retry");
    assert_ne!(computing_20122.sha256, old_computing_sha);
    let computing_20222 = state
        .steps
        .iter()
        .find(|step| step.project_id == "computing" && step.port == 20222)
        .unwrap();
    assert_eq!(computing_20222.status, "failed");
    assert!(computing_20222.error.contains("模拟局部重发失败"));
    let portal_step = state
        .steps
        .iter()
        .find(|step| step.project_id == "portal" && step.port == 20122)
        .unwrap();
    assert_eq!(portal_step.status, "success");
    assert_eq!(portal_step.sha256, "sha-portal-20122");
    let error = world
        .service
        .production_confirm_unlock_with(&json!({ "confirm": true }), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("只有全部已尝试项目的步骤成功后"));

    calls.clear();
    let value = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["computing"] }),
            Some("req-resend-3".into()),
            true,
            fake_artifacts,
            |job, _request_id, _token| {
                calls.push((job.project_id.clone(), job.target.port));
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    assert_eq!(
        calls,
        vec![("computing".into(), 20122), ("computing".into(), 20222)]
    );
    assert_eq!(state.phase, "waiting-confirm");
    assert!(state.gate_open);
    assert!(world.first.has(GATE_ENABLED_PATH));
    assert!(world.second.has(GATE_ENABLED_PATH));
    assert!(production_ready_to_confirm(&state));
}

#[tokio::test]
async fn production_run_failure_and_cancel_keep_gate_open() {
    let world = GateWorld::both_enabled("prod-run-failure");
    world.open_gate().await;
    let error = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["admin", "computing"] }),
            Some("req-fail".into()),
            false,
            fake_artifacts,
            |job, _request_id, _token| {
                if job.project_id == "admin" && job.target.port == 20222 {
                    std::future::ready((Err("模拟上传失败".into()), vec!["failed log".into()]))
                } else {
                    let outcome = step_outcome(&job.project_id, job.target.port);
                    std::future::ready((Ok(outcome), Vec::new()))
                }
            },
        )
        .await
        .unwrap_err();
    assert!(error.contains("模拟上传失败"));
    let state = world.state();
    assert_eq!(state.phase, "failed");
    assert_eq!(state.selected_projects, vec!["admin", "computing"]);
    assert_eq!(state.attempted_projects, vec!["admin", "computing"]);
    assert!(state.gate_open);
    assert!(!state.gate_closed);
    assert!(state.active_request_id.is_empty());
    assert!(state.last_error.contains("模拟上传失败"));
    assert!(state.logs.iter().any(|line| line.contains("failed log")));
    assert_eq!(
        state
            .steps
            .iter()
            .find(|step| step.project_id == "admin" && step.port == 20122)
            .unwrap()
            .status,
        "success"
    );
    let failed = state
        .steps
        .iter()
        .find(|step| step.project_id == "admin" && step.port == 20222)
        .unwrap();
    assert_eq!(failed.status, "failed");
    assert!(failed.error.contains("模拟上传失败"));
    for port in PRODUCTION_PORTS {
        let step = state
            .steps
            .iter()
            .find(|step| step.project_id == "computing" && step.port == port)
            .unwrap();
        assert_eq!(step.status, "pending");
    }
    assert!(world.first.has(GATE_ENABLED_PATH));
    assert!(world.second.has(GATE_ENABLED_PATH));

    let value = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["admin"] }),
            Some("req-resend-admin".into()),
            true,
            fake_artifacts,
            |job, _request_id, _token| {
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    assert_eq!(state.phase, "failed");
    assert!(state.last_error.contains("仍有已尝试项目的步骤未成功"));
    assert_eq!(state.attempted_projects, vec!["admin", "computing"]);
    assert_eq!(
        state
            .steps
            .iter()
            .find(|step| step.project_id == "admin" && step.port == 20222)
            .unwrap()
            .status,
        "success"
    );

    let error = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["admin", "computing"] }),
            Some("req-cancel".into()),
            true,
            fake_artifacts,
            |job, _request_id, token| {
                if job.project_id == "computing" && job.target.port == 20122 {
                    token.cancel();
                }
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap_err();
    assert!(error.contains("已取消"));
    let state = world.state();
    assert_eq!(state.phase, "cancelled");
    assert!(state.last_error.contains("已取消"));
    assert!(state.gate_open);
    assert!(state
        .logs
        .iter()
        .any(|line| line.contains("门禁保持开启")));
    assert_eq!(
        state
            .steps
            .iter()
            .find(|step| step.project_id == "admin" && step.port == 20122)
            .unwrap()
            .status,
        "success"
    );
    assert_eq!(
        state
            .steps
            .iter()
            .find(|step| step.project_id == "computing" && step.port == 20122)
            .unwrap()
            .status,
        "success"
    );
    let cancelled = state
        .steps
        .iter()
        .find(|step| step.project_id == "computing" && step.port == 20222)
        .unwrap();
    assert_eq!(cancelled.status, "cancelled");
    assert_eq!(cancelled.error, "已取消");
    assert!(world.first.has(GATE_ENABLED_PATH));
    assert!(world.second.has(GATE_ENABLED_PATH));

    let error = world
        .service
        .production_confirm_unlock_with(&json!({ "confirm": true }), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("只有全部已尝试项目的步骤成功后"));
    assert!(world.first.has(GATE_ENABLED_PATH));
    assert!(world.second.has(GATE_ENABLED_PATH));
}

#[tokio::test]
async fn production_confirm_unlock_rolls_back_and_then_completes() {
    let world = GateWorld::both_enabled("prod-unlock");
    world.open_gate().await;
    let error = world
        .service
        .production_confirm_unlock_with(&json!({ "confirm": true }), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("只有全部已尝试项目的步骤成功后"));
    assert!(world.first.has(GATE_ENABLED_PATH));
    assert!(world.second.has(GATE_ENABLED_PATH));

    world
        .service
        .production_run_with(
            &json!({ "projectIds": ["admin"] }),
            Some("req-unlock".into()),
            false,
            fake_artifacts,
            |job, _request_id, _token| {
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap();
    assert_eq!(world.state().phase, "waiting-confirm");

    FakeRemote::set_failure(&world.second.fail_remove_contains, GATE_ENABLED_PATH);
    let error = world
        .service
        .production_confirm_unlock_with(&json!({ "confirm": true }), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("解除 20222 门禁失败"));
    let state = world.state();
    assert_eq!(state.phase, "waiting-confirm");
    assert!(state.gate_open);
    assert!(state.last_error.contains("解除 20222 门禁失败"));
    assert_eq!(world.first.file(GATE_ENABLED_PATH).unwrap(), GATE_OPEN_BYTES);
    assert!(world.second.has(GATE_ENABLED_PATH));

    let value = world
        .service
        .production_confirm_unlock_with(&json!({ "confirm": true }), world.runner())
        .await
        .unwrap();
    let state: ProductionReleaseState = serde_json::from_value(value).unwrap();
    assert_eq!(state.phase, "completed");
    assert!(!state.gate_open);
    assert!(state.gate_closed);
    assert!(state.last_error.is_empty());
    assert!(state.confirmed_at_ms.is_some());
    assert!(state.completed_at_ms.is_some());
    assert!(state
        .logs
        .iter()
        .any(|line| line.contains("最终确认") || line.contains("本次正式环境部署结束")));
    assert!(!world.first.has(GATE_ENABLED_PATH));
    assert!(!world.second.has(GATE_ENABLED_PATH));
    let error = world
        .service
        .production_confirm_unlock_with(&json!({ "confirm": true }), world.runner())
        .await
        .unwrap_err();
    assert!(error.contains("只有全部已尝试项目的步骤成功后"));
}

async fn expect_production_preflight_error(
    service: &DeployService,
    params: Value,
    targets: Vec<DeployTarget>,
    needle: &str,
) {
    service.write_targets(&targets).unwrap();
    let error = service
        .production_run_with(
            &params,
            Some("req-preflight".into()),
            false,
            fake_artifacts,
            |job, _request_id, _token| {
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap_err();
    assert!(
        error.contains(needle),
        "expected error containing {needle}, got {error}"
    );
    assert_eq!(service.read_production_state().unwrap().phase, "gate-open");
}

#[tokio::test]
async fn production_run_preflight_requires_gate_targets_and_credentials() {
    let world = GateWorld::both_enabled("prod-preflight");
    let error = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["admin"] }),
            None,
            false,
            fake_artifacts,
            |job, _request_id, _token| {
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap_err();
    assert!(error.contains("请先完成门禁编辑"));

    world
        .service
        .production_gate_prepare_with(world.runner())
        .await
        .unwrap();
    let error = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["admin"] }),
            None,
            false,
            fake_artifacts,
            |job, _request_id, _token| {
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap_err();
    assert!(error.contains("请先完成门禁编辑"));
    world
        .service
        .production_gate_save_with(&json!({ "gateJson": valid_gate_payload() }), world.runner())
        .await
        .unwrap();
    let error = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["admin"] }),
            None,
            false,
            fake_artifacts,
            |job, _request_id, _token| {
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap_err();
    assert!(error.contains("请先完成门禁编辑"));
    world
        .service
        .production_gate_open_with(world.runner())
        .await
        .unwrap();

    let base = production_targets();
    expect_production_preflight_error(
        &world.service,
        json!({ "projectIds": [] }),
        base.clone(),
        "请至少选择一个正式发布项目",
    )
    .await;
    expect_production_preflight_error(
        &world.service,
        json!({ "projectIds": ["unknown"] }),
        base.clone(),
        "未知正式发布项目",
    )
    .await;
    expect_production_preflight_error(
        &world.service,
        json!({ "projectIds": ["admin", 2] }),
        base.clone(),
        "只能包含项目 id 字符串",
    )
    .await;
    expect_production_preflight_error(
        &world.service,
        json!({}),
        base.clone(),
        "请至少选择一个正式发布项目",
    )
    .await;

    let mut targets = base.clone();
    targets.retain(|target| {
        !(target.project_id.as_deref() == Some("computing") && target.port == 20122)
    });
    expect_production_preflight_error(
        &world.service,
        json!({ "projectIds": ["computing"] }),
        targets,
        "正式目标未配置",
    )
    .await;

    let mut targets = base.clone();
    targets.push(production_target_for("admin", 20122));
    expect_production_preflight_error(
        &world.service,
        json!({ "projectIds": ["admin"] }),
        targets,
        "存在歧义",
    )
    .await;

    let mut targets = base.clone();
    for target in &mut targets {
        if target.project_id.as_deref() == Some("admin") && target.port == 20122 {
            target.host = "10.10.48.194".into();
        }
    }
    expect_production_preflight_error(
        &world.service,
        json!({ "projectIds": ["admin"] }),
        targets,
        "正式目标未配置",
    )
    .await;

    let mut targets = base.clone();
    for target in &mut targets {
        if target.project_id.as_deref() == Some("portal") && target.port == 20122 {
            target.port = 20123;
        }
    }
    expect_production_preflight_error(
        &world.service,
        json!({ "projectIds": ["portal"] }),
        targets,
        "正式目标未配置",
    )
    .await;

    let mut targets = base.clone();
    for target in &mut targets {
        if target.project_id.as_deref() == Some("portal") && target.port == 20222 {
            target.remote_root = "/docker/site/wrong".into();
        }
    }
    expect_production_preflight_error(
        &world.service,
        json!({ "projectIds": ["portal"] }),
        targets,
        "正式远端目录必须是 /docker/site/portal",
    )
    .await;

    let mut targets = base.clone();
    for target in &mut targets {
        if target.project_id.as_deref() == Some("admin") {
            target.project_id = None;
        }
    }
    expect_production_preflight_error(
        &world.service,
        json!({ "projectIds": ["admin"] }),
        targets,
        "正式目标未配置",
    )
    .await;

    let mut targets = base.clone();
    for target in &mut targets {
        if target.project_id.as_deref() == Some("portal") && target.port == 20122 {
            target.host_key_fingerprint.clear();
        }
    }
    expect_production_preflight_error(
        &world.service,
        json!({ "projectIds": ["portal"] }),
        targets,
        "尚未确认 SSH 主机指纹",
    )
    .await;

    world.service.write_targets(&base).unwrap();
    world
        .service
        .write_secret(
            "prod-portal-20222",
            &DeploySecret {
                password: None,
                passphrase: None,
            },
        )
        .unwrap();
    let error = world
        .service
        .production_run_with(
            &json!({ "projectIds": ["portal"] }),
            Some("req-preflight".into()),
            false,
            fake_artifacts,
            |job, _request_id, _token| {
                let outcome = step_outcome(&job.project_id, job.target.port);
                std::future::ready((Ok(outcome), Vec::new()))
            },
        )
        .await
        .unwrap_err();
    assert!(error.contains("没有可用 SSH 密码"));
    assert_eq!(world.state().phase, "gate-open");
}

#[test]
fn production_targets_map_fixed_projects_and_directories() {
    assert_eq!(
        production_remote_root("admin").unwrap(),
        "/docker/site/model-management"
    );
    assert_eq!(
        production_remote_root("computing").unwrap(),
        "/docker/site/model"
    );
    assert_eq!(
        production_remote_root("portal").unwrap(),
        "/docker/site/portal"
    );
    assert!(production_remote_root("unknown").is_err());
    assert!(production_remote_root("ADMIN").is_err());

    let root = temp_dir("prod-target-directories");
    let service = DeployService::new(root.join("state"), root.join("packrunner"), None);
    service.write_targets(&production_targets()).unwrap();
    let admin = service.production_target("admin", 20122).unwrap();
    assert_eq!(admin.remote_root, "/docker/site/model-management");
    assert_eq!(admin.zip_prefix.as_deref(), Some("dist/production"));
    let computing = service.production_target("computing", 20222).unwrap();
    assert_eq!(computing.remote_root, "/docker/site/model");
    assert_eq!(computing.zip_prefix, None);
    assert_eq!(computing.port, 20222);
    assert_eq!(computing.host, PRODUCTION_HOST);
    let portal = service.production_target("portal", 20222).unwrap();
    assert_eq!(portal.remote_root, "/docker/site/portal");
    assert_eq!(portal.zip_prefix, None);
    assert!(service.production_target("unknown", 20122).is_err());

    let gate_target = service.production_port_target(20122).unwrap();
    assert_eq!(gate_target.host, PRODUCTION_HOST);
    assert_eq!(gate_target.port, 20122);
    service.write_targets(&[]).unwrap();
    let error = service.production_port_target(20222).unwrap_err();
    assert!(error.contains("正式目标未配置"));
    let _ = fs::remove_dir_all(root);
}
