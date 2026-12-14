use anyhow::Result;

/// トークンなどの秘密情報を OS の安全な保管庫に保存する。
///
/// 実装は platform 側（Windows なら資格情報マネージャー）が提供する。
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>>;
    fn set(&self, key: &str, value: &str) -> Result<()>;
    /// 存在しないキーの削除は成功扱い。
    fn delete(&self, key: &str) -> Result<()>;
}
