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
    fail_upload: Mutex<Option<String>>,
    fail_verify: Mutex<Option<String>>,
    fail_shell_contains: Mutex<Option<String>>,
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
