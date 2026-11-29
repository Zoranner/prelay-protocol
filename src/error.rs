use serde::{Deserialize, Serialize};

macro_rules! stable_error_codes {
    (
        $(#[$meta:meta])*
        $vis:vis enum $name:ident {
            $($variant:ident => $code:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
        #[serde(rename_all = "snake_case")]
        $vis enum $name {
            $($variant),+
        }

        impl $name {
            /// 本枚举的全部稳定错误码。枚举、`as_str` 与 `ALL` 由同一份列表生成。
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $code),+
                }
            }
        }
    };
}

stable_error_codes! {
    #[doc = "管理 API 的稳定错误码。"]
    #[doc = ""]
    #[doc = "新增码只需在列表中增加一行；枚举变体、稳定字符串和 `ALL` 会同时生成。"]
    pub enum ProtocolErrorCode {
        IdentityAlreadyRegistered => "identity_already_registered",
        ComputerDomainNotAllowed => "computer_domain_not_allowed",
        ClientUpdateUnavailable => "client_update_unavailable",
        ExtensionCatalogUnavailable => "extension_catalog_unavailable",
        ExtensionContentInvalid => "extension_content_invalid",
        ExtensionNotFound => "extension_not_found",
        ExtensionVersionNotFound => "extension_version_not_found",
        ExtensionInstallUnsupported => "extension_install_unsupported",
        InvalidProviderSharing => "invalid_provider_sharing",
        ProviderSharingNotAllowed => "provider_sharing_not_allowed",
        ProviderNotVisible => "provider_not_visible",
        ProviderNotUsable => "provider_not_usable",
        ProviderRouteUnavailable => "provider_route_unavailable",
        ProviderUpstreamUnavailable => "provider_upstream_unavailable",
        ProviderModelRetired => "provider_model_retired",
        ProviderTypeUnsupported => "provider_type_unsupported",
        EndpointModelDuplicate => "endpoint_model_duplicate",
        EndpointModelNotInProviderModels => "endpoint_model_not_in_provider_models",
        InvalidCredential => "invalid_credential",
        NotFound => "not_found",
        ValidationFailed => "validation_failed",
        ServiceUnavailable => "service_unavailable",
        Internal => "internal",
    }
}

stable_error_codes! {
    #[doc = "推理接口（`/v1/*`）的错误码。"]
    #[doc = ""]
    #[doc = "与 [`ProtocolErrorCode`] 分开维护：`/v1` 面向 OpenAI 兼容客户端，"]
    #[doc = "码值和 `type` 遵循 OpenAI 错误体的语义，不复用管理面的业务码。"]
    pub enum V1ErrorCode {
        InvalidRequestError => "invalid_request_error",
        UnsupportedParameter => "unsupported_parameter",
        PreviousResponseNotFound => "previous_response_not_found",
        PayloadTooLarge => "payload_too_large",
        InvalidApiKey => "invalid_api_key",
        NotFound => "not_found",
        MethodNotAllowed => "method_not_allowed",
        PermissionDenied => "permission_denied",
        ServiceUnavailable => "service_unavailable",
        UpstreamStatus => "upstream_status",
        UpstreamConnect => "upstream_connect",
        UpstreamInvalidResponse => "upstream_invalid_response",
        SharedQuotaExhausted => "shared_quota_exhausted",
        RecordingUnavailable => "recording_unavailable",
        Internal => "internal",
    }
}

macro_rules! activity_error_codes {
    (
        $(#[$meta:meta])*
        $vis:vis struct $name:ident {
            $($variant:ident => $code:literal),+ $(,)?
        }
    ) => {
        $(#[$meta])*
        $vis struct $name;

        impl $name {
            $(pub const $variant: &'static str = $code;)+

            /// 活动记录的全部稳定错误码。
            pub const ALL: &'static [&'static str] = &[$($code),+];
        }
    };
}

activity_error_codes! {
    #[doc = "活动记录的错误码。"]
    #[doc = ""]
    #[doc = "活动码是独立码空间，由管理 API 的活动记录响应和客户端文案共同消费。"]
    #[doc = "新增码只需在列表中增加一行；常量与 `ALL` 会同时生成。"]
    pub struct ActivityErrorCode {
        UPSTREAM_STATUS => "upstream_status",
        UPSTREAM_CONNECT => "upstream_connect",
        UPSTREAM_RESPONSE_HEAD_TIMEOUT => "upstream_response_head_timeout",
        UPSTREAM_INVALID_RESPONSE => "upstream_invalid_response",
        UPSTREAM_BODY => "upstream_body",
        UPSTREAM_ERROR => "upstream_error",
        EMPTY_STREAM => "empty_stream",
        STREAM_ERROR => "stream_error",
        DOWNSTREAM_DISCONNECT => "downstream_disconnect",
        ACTIVITY_ROLLOUT_INCOMPLETE => "activity_rollout_incomplete",
        ACTIVITY_INTERRUPTED => "activity_interrupted",
    }
}

/// 管理 API 错误响应体。
///
/// `code` 保留字符串而不是枚举：服务端新增错误码时，旧客户端仍能解析并回退到通用文案。
/// 服务端构造时使用 [`ProtocolErrorBody::new`]，保证写入的是 [`ProtocolErrorCode`] 的稳定取值。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProtocolErrorBody {
    pub code: String,
    pub message: String,
}

impl ProtocolErrorBody {
    pub fn new(code: ProtocolErrorCode, message: impl Into<String>) -> Self {
        Self {
            code: code.as_str().to_owned(),
            message: message.into(),
        }
    }
}

/// 管理 API 的统一错误响应：`{"error": {"code": "...", "message": "..."}}`。
///
/// `message` 只给开发排障，单条消息只用一种语言，不写面向用户的文案；
/// 面向用户的文案由客户端按 `code` 决定。
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProtocolErrorResponse {
    pub error: ProtocolErrorBody,
}

impl ProtocolErrorResponse {
    pub fn new(code: ProtocolErrorCode, message: impl Into<String>) -> Self {
        Self {
            error: ProtocolErrorBody::new(code, message),
        }
    }
}
