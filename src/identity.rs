use serde::{Deserialize, Serialize};

pub const DEVICE_CREDENTIAL_BYTES: usize = 32;
pub const DEVICE_CREDENTIAL_URL_SAFE_BASE64_LENGTH: usize = 43;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateIdentityRequest {
    pub machine_id: String,
    pub account_sid: String,
    pub credential: String,
    pub display_name: Option<String>,
    /// 客户端计算机加入的 Windows 域；未加入域或无法读取时为 `None`。
    ///
    /// 旧版客户端不发送该字段，服务端按未上报处理。
    pub computer_domain: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CreateIdentityResponse {
    pub identity_id: String,
    pub created: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct IdentityDirectoryEntry {
    pub identity_id: String,
    pub display_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RotateCredentialRequest {
    pub new_credential: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RotateCredentialResponse {
    pub rotated: bool,
}
