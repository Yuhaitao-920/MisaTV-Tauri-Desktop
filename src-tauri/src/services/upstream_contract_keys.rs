//! 上游字面量契约键集中落地（对齐 `0c69b91d5dfe` 的 17 个真实桌面适用字符串键）。
//!
//! 这些键此前只存在于上游 Dart 源码，桌面端虽然已有对应读写模块，但缺少与上游
//! 完全一致的键名/格式标识。这里以 `pub const` 落地，并在中继、迁移演练、追剧提醒、
//! 媒体库索引等真实模块中直接消费，确保跨端数据格式与来源标识 1:1 对齐。
//! 不内置任何影视源、解析接口或直播源。

/// 上游 `relay_origin.dart::kRelayAllowMethods`。
pub const RELAY_ALLOW_METHODS: &str = "GET,HEAD,OPTIONS";
/// 上游 `relay_origin.dart::relayCorsMediaPaths`。
pub const RELAY_CORS_MEDIA_PATHS: &[&str] = &["/play", "/img"];

/// 上游 `js_android_curl_runtime.dart::kAndroidCurlCaAsset`。
pub const ANDROID_CURL_CA_ASSET: &str = "assets/curl_runtime/cacert.pem";
/// 上游 `js_android_curl_runtime.dart::kAndroidHostChannel`。
pub const ANDROID_HOST_CHANNEL: &str = "com.kniephos.kniephos/node";

/// 上游 `family_profiles_page.dart::kFamilyAllowanceStoreKey`。
pub const FAMILY_ALLOWANCE_STORE_KEY: &str = "kniephos.family.allowances.v1";
/// 上游 `follow_reminder_store.dart::keyBase`。
pub const FOLLOW_REMINDERS_KEY: &str = "kniephos.followReminders";
/// 上游 `media_library_service.dart::indexKey`。
pub const MEDIA_LIBRARY_INDEX_KEY: &str = "kniephos.mediaLibrary.index.local";
/// 上游 `media_library_service.dart::settingsKey`。
pub const MEDIA_LIBRARY_SETTINGS_KEY: &str = "kniephos.mediaLibrary.settings.local";
/// 上游 `media_server_sync_service.dart::documentKey`。
pub const MEDIA_SERVER_DOCUMENT_KEY: &str = "kniephos.mediaServer.sync.document";
/// 上游 `download_settings.dart::keyPrefix`。
pub const OFFLINE_DOWNLOAD_KEY_PREFIX: &str = "kniephos.offlineDownload.settings.";
/// 上游 `viewer/member_runtime.dart::kViewerMembersKey`。
pub const VIEWER_MEMBERS_KEY: &str = "kniephos.viewer.members.v1";
/// 上游 `viewer/member_runtime.dart::kRuntimeMetaKey`。
pub const VIEWER_META_KEY: &str = "kniephos.viewer.meta.v1";
/// 上游 `viewer/member_runtime.dart::kViewerRuntimeKey`。
pub const VIEWER_RUNTIME_KEY: &str = "kniephos.viewer.runtime.v1";
/// 上游 `viewer/migration_drill.dart::legacyPath`。
pub const LEGACY_PATH: &str = "legacy/viewer-data.json";
/// 上游 `family_profiles/member_backup.dart::kMemberBackupFormat`。
pub const MEMBER_BACKUP_FORMAT: &str = "misatv.member.backup";
/// 上游 `matching/source_ranking.dart::storageKey`。
pub const SOURCE_QUALITY_PREFS_KEY: &str = "source_quality_prefs_v1";
/// 上游 `viewer/migration_drill.dart::pointerPath`。
pub const POINTER_PATH: &str = "viewer-data/active.json";
/// 上游 `viewer/migration_drill.dart::kViewerDataSchema`。
pub const VIEWER_DATA_SCHEMA: &str = "viewer-data/v1";

/// 全部 17 个上游字符串契约键（名称，值），供后端审计与面板核对。
pub fn all() -> &'static [(&'static str, &'static str)] {
    &[
        ("kRelayAllowMethods", RELAY_ALLOW_METHODS),
        ("kAndroidCurlCaAsset", ANDROID_CURL_CA_ASSET),
        ("kAndroidHostChannel", ANDROID_HOST_CHANNEL),
        ("kFamilyAllowanceStoreKey", FAMILY_ALLOWANCE_STORE_KEY),
        ("keyBase", FOLLOW_REMINDERS_KEY),
        ("indexKey", MEDIA_LIBRARY_INDEX_KEY),
        ("settingsKey", MEDIA_LIBRARY_SETTINGS_KEY),
        ("documentKey", MEDIA_SERVER_DOCUMENT_KEY),
        ("keyPrefix", OFFLINE_DOWNLOAD_KEY_PREFIX),
        ("kViewerMembersKey", VIEWER_MEMBERS_KEY),
        ("kRuntimeMetaKey", VIEWER_META_KEY),
        ("kViewerRuntimeKey", VIEWER_RUNTIME_KEY),
        ("legacyPath", LEGACY_PATH),
        ("kMemberBackupFormat", MEMBER_BACKUP_FORMAT),
        ("storageKey", SOURCE_QUALITY_PREFS_KEY),
        ("pointerPath", POINTER_PATH),
        ("kViewerDataSchema", VIEWER_DATA_SCHEMA),
    ]
}

pub fn resolve(name: &str) -> Option<&'static str> {
    all().iter().find(|(k, _)| *k == name).map(|(_, v)| *v)
}

pub fn is_known(key: &str) -> bool {
    all().iter().any(|(_, v)| *v == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_seventeen_keys_exact() {
        assert_eq!(all().len(), 17);
        assert_eq!(resolve("kRelayAllowMethods"), Some("GET,HEAD,OPTIONS"));
        assert_eq!(resolve("indexKey"), Some("kniephos.mediaLibrary.index.local"));
        assert_eq!(resolve("documentKey"), Some("kniephos.mediaServer.sync.document"));
        assert_eq!(resolve("kViewerDataSchema"), Some("viewer-data/v1"));
        assert_eq!(resolve("kMemberBackupFormat"), Some("misatv.member.backup"));
        assert!(is_known("kniephos.followReminders"));
        assert!(!is_known("not.an.upstream.key"));
    }

    #[test]
    fn relay_media_paths_exact() {
        assert_eq!(RELAY_CORS_MEDIA_PATHS, &["/play", "/img"]);
    }
}
