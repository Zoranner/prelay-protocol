use std::fmt::Debug;

use prelay_protocol::{
    endpoints::{EndpointModelResponse, UpdateEndpointRequest},
    stats::{
        ActivitySummary, LeaderboardMetric, ModelStatsSummary, ProviderStatsSummary, StatsOverview,
        TokenUsageTimelinePoint, UserLeaderboardEntry,
    },
};
use prelay_protocol::{
    ActivityErrorCode, CatalogImageGenerationModelResponse, CatalogLanguageModelResponse,
    CatalogProviderResponse, CreateEndpointRequest, CreateIdentityRequest, CreateIdentityResponse,
    CreateProviderRequest, EndpointModelInput, EndpointResponse, ProtocolErrorCode,
    ProviderAuthScheme, ProviderCapabilityOverrides, ProviderCatalogResponse, ProviderCredential,
    ProviderOperationResponse, ProviderProtocol, ProviderProtocolBaseUrl, ProviderProtocolBaseUrls,
    ProviderQuota, ProviderQuotaMode, ProviderQuotaResponse, ProviderRating, ProviderResponse,
    ProviderSharingResponse, ProviderSharingUserInput, ProviderSharingUserResponse,
    ProviderUsageResponse, ProviderUsageUser, ProviderVisibility, QuotaBalance, QuotaBalancePart,
    QuotaError, QuotaErrorCode, QuotaUnit, QuotaWindow, QuotaWindowKind, RotateCredentialRequest,
    RotateCredentialResponse, ShareOutputTokensPerSecondUpdate, ShareQuotaAccumulate,
    ShareQuotaRule, TestProviderProtocolRequest, UpdateProviderRequest,
    UpdateProviderSharingRequest,
};
use serde::{de::DeserializeOwned, Serialize};

fn assert_json_round_trip<T>(value: T)
where
    T: Debug + DeserializeOwned + PartialEq + Serialize,
{
    let json = serde_json::to_value(&value).unwrap();
    assert_eq!(serde_json::from_value::<T>(json).unwrap(), value);
}

fn capabilities() -> ProviderCapabilityOverrides {
    ProviderCapabilityOverrides {
        protocol_base_urls: Some(ProviderProtocolBaseUrls {
            openai: Some("https://api.example/v1".into()),
            images_generations: Some("https://images.example/v1".into()),
            ..Default::default()
        }),
        tool_calls: Some(true),
        ..Default::default()
    }
}

#[test]
fn provider_capabilities_omit_legacy_upstream_protocols() {
    let value = serde_json::to_value(capabilities()).expect("serialize capabilities");
    assert!(value.get("upstream_protocols").is_none());
}

#[test]
fn provider_capabilities_ignore_legacy_upstream_protocols() {
    let capabilities: ProviderCapabilityOverrides = serde_json::from_value(serde_json::json!({
        "upstream_protocols": ["openai"],
        "tool_calls": true
    }))
    .expect("deserialize capabilities");

    assert_eq!(capabilities.tool_calls, Some(true));
}

#[test]
fn provider_catalog_dtos_separate_model_categories_and_protocols() {
    let catalog = ProviderCatalogResponse {
        language_models: vec![CatalogLanguageModelResponse {
            id: "gpt-5".into(),
            vendor_id: Some("openai".into()),
            display_name: "GPT-5".into(),
            description: Some("Reasoning model".into()),
            reasoning_efforts: Some(vec!["low".into(), "high".into()]),
            default_reasoning_effort: Some("low".into()),
            context_window: Some(128_000),
            max_context_window: Some(256_000),
            effective_context_window_percent: Some(100),
            input_modalities: Some(vec!["text".into()]),
            supports_parallel_tool_calls: Some(true),
            supports_reasoning_summaries: Some(true),
            supports_image_detail_original: None,
            support_verbosity: Some(true),
            default_verbosity: Some("medium".into()),
            apply_patch_tool_type: None,
            web_search_tool_type: None,
            supports_search_tool: None,
            truncation_policy: None,
            reasoning_summary_format: None,
            default_reasoning_summary: None,
            shell_type: None,
            visibility: Some("public".into()),
            supported_in_api: Some(true),
            priority: Some(1),
            base_instructions: None,
            experimental_supported_tools: None,
            minimal_client_version: None,
        }],
        image_generation_models: vec![CatalogImageGenerationModelResponse {
            id: "gpt-image-1".into(),
            vendor_id: Some("openai".into()),
            display_name: "GPT Image 1".into(),
            description: None,
            input_modalities: Some(vec!["text".into()]),
            output_modalities: Some(vec!["image".into()]),
            sizes: None,
            quality_options: None,
            background_options: None,
            output_formats: None,
            supports_editing: None,
            supports_mask: None,
            supports_reference_images: None,
            visibility: None,
            supported_in_api: None,
            priority: None,
        }],
        providers: vec![CatalogProviderResponse {
            id: "gotoken".into(),
            name: "GoToken 套餐".into(),
            rating: Some(ProviderRating::Aa),
            auth_scheme: ProviderAuthScheme::Bearer,
            base_url: "https://gotoken.cc".into(),
            protocols: vec![
                ProviderProtocol::ChatCompletions,
                ProviderProtocol::Responses,
                ProviderProtocol::ImagesGenerations,
            ],
            deprecated: false,
            protocol_base_urls: vec![ProviderProtocolBaseUrl {
                protocol: ProviderProtocol::ImagesGenerations,
                base_url: "https://gotoken.cc/v1".into(),
            }],
            language_models: vec![],
            image_generation_models: vec!["gpt-image-1".into()],
        }],
    };

    assert_json_round_trip(catalog.clone());
    let json = serde_json::to_value(catalog).unwrap();
    assert_eq!(json["language_models"][0]["id"], "gpt-5");
    assert_eq!(json["language_models"][0]["vendor_id"], "openai");
    assert_eq!(json["language_models"][0]["display_name"], "GPT-5");
    assert_eq!(
        json["language_models"][0]["reasoning_efforts"],
        serde_json::json!(["low", "high"])
    );
    assert_eq!(json["image_generation_models"][0]["id"], "gpt-image-1");
    assert_eq!(json["image_generation_models"][0]["vendor_id"], "openai");
    assert_eq!(
        json["image_generation_models"][0]["display_name"],
        "GPT Image 1"
    );
    assert_eq!(
        json["image_generation_models"][0]["output_modalities"],
        serde_json::json!(["image"])
    );
    assert_eq!(
        json["providers"][0]["protocols"],
        serde_json::json!(["chat_completions", "responses", "images_generations"])
    );
    assert_eq!(json["providers"][0]["rating"], "AA");
}

#[test]
fn management_requests_round_trip_without_client_identity_id() {
    let register = CreateIdentityRequest {
        machine_id: "machine-a".into(),
        account_sid: "S-1-5-21-100".into(),
        credential: "client-generated-credential".into(),
        display_name: Some("Ada Lovelace".into()),
        computer_domain: Some("corp.example.com".into()),
    };
    let provider = CreateProviderRequest {
        name: "DeepSeek".into(),
        provider_type: "openai_compatible".into(),
        base_url: "https://api.deepseek.com".into(),
        api_key: "sk-test".into(),
        capabilities: Some(capabilities()),
        models: None,
    };
    let update = UpdateProviderRequest {
        name: Some("DeepSeek Production".into()),
        capabilities: Some(capabilities()),
        ..Default::default()
    };
    let endpoint = CreateEndpointRequest {
        name: "OpenAI tools".into(),
        protocol: Some("openai".into()),
        models: vec![EndpointModelInput {
            provider_id: "provider-a".into(),
            upstream_model: "deepseek-chat".into(),
        }],
    };
    let endpoint_update = UpdateEndpointRequest {
        name: Some("OpenAI tools production".into()),
        protocol: Some("responses".into()),
        models: Some(vec![EndpointModelInput {
            provider_id: "provider-a".into(),
            upstream_model: "deepseek-reasoner".into(),
        }]),
    };
    let empty_endpoint_update = UpdateEndpointRequest::default();

    assert_json_round_trip(register.clone());
    assert_json_round_trip(provider.clone());
    assert_json_round_trip(update.clone());
    assert_json_round_trip(endpoint);
    assert_json_round_trip(endpoint_update);
    assert_json_round_trip(empty_endpoint_update.clone());

    assert!(serde_json::to_value(register)
        .unwrap()
        .get("identity_id")
        .is_none());
    assert!(serde_json::to_value(&provider)
        .unwrap()
        .get("identity_id")
        .is_none());
    assert_eq!(
        serde_json::to_value(provider).unwrap()["capabilities"]["protocol_base_urls"]
            ["images_generations"],
        "https://images.example/v1"
    );
    assert_eq!(
        serde_json::to_value(update).unwrap()["api_key"],
        serde_json::Value::Null
    );
    let empty_endpoint_update_json = serde_json::to_value(empty_endpoint_update).unwrap();
    assert_eq!(empty_endpoint_update_json["name"], serde_json::Value::Null);
    assert_eq!(
        empty_endpoint_update_json["protocol"],
        serde_json::Value::Null
    );
    assert_eq!(
        empty_endpoint_update_json["models"],
        serde_json::Value::Null
    );
}

#[test]
fn management_responses_and_stats_round_trip() {
    assert_json_round_trip(CreateIdentityResponse {
        identity_id: "identity-a".into(),
        created: true,
    });
    assert_json_round_trip(RotateCredentialRequest {
        new_credential: "next-client-credential".into(),
    });
    assert_json_round_trip(RotateCredentialResponse { rotated: true });
    assert_json_round_trip(ProviderResponse {
        id: "provider-a".into(),
        name: "DeepSeek".into(),
        provider_type: "openai_compatible".into(),
        deprecated: false,
        base_url: "https://api.deepseek.com".into(),
        capabilities: capabilities(),
        upstream_protocols: vec!["openai".into(), "responses".into()],
        models: Vec::new(),
        created_at: "2026-08-13T00:00:00Z".into(),
        owner_identity_id: "identity-a".into(),
        owner_display_name: "研发一组".into(),
        visibility: ProviderVisibility::Private,
        credential: Some(ProviderCredential {
            api_key: "sk-test".into(),
            api_key_masked: "********".into(),
        }),
    });
    assert_json_round_trip(EndpointResponse {
        id: "endpoint-a".into(),
        name: "OpenAI tools".into(),
        protocol: "openai".into(),
        token: "endpoint-token".into(),
        models: vec![EndpointModelResponse {
            id: "endpoint-model-a".into(),
            endpoint_id: "endpoint-a".into(),
            model_name: "assistant".into(),
            display_name: "Assistant".into(),
            provider_id: "provider-a".into(),
            upstream_model: "deepseek-chat".into(),
            created_at: "2026-08-13T00:00:00Z".into(),
        }],
        created_at: "2026-08-13T00:00:00Z".into(),
    });
    assert_json_round_trip(StatsOverview {
        total_requests: 12,
        successful_requests: 10,
        failed_requests: 2,
        input_tokens: 123,
        total_input_tokens: 140,
        output_tokens: 456,
        cache_read_tokens: 8,
        cache_write_tokens: 9,
        average_latency_ms: Some(789),
    });
    assert_json_round_trip(TokenUsageTimelinePoint {
        bucket: "2026-08-22".into(),
        input_tokens: 123,
        total_input_tokens: 140,
        output_tokens: 456,
        cache_read_tokens: 78,
        cache_write_tokens: 9,
    });
    assert_json_round_trip(ActivitySummary {
        id: "activity-a".into(),
        created_at: "2026-08-13T00:00:00Z".into(),
        protocol_in: Some("responses".into()),
        protocol_upstream: None,
        endpoint_name: Some("生产接入点".into()),
        provider_name: Some("DeepSeek".into()),
        model_requested: Some("assistant".into()),
        model_requested_display_name: Some("Assistant".into()),
        model_upstream: Some("deepseek-chat".into()),
        model_upstream_display_name: Some("DeepSeek Chat".into()),
        status: "success".into(),
        http_status: Some(200),
        error_code: None,
        error_message: None,
        input_tokens: Some(123),
        output_tokens: Some(456),
        is_streaming: Some(true),
        first_token_ms: Some(120),
        cache_read_tokens: Some(32),
        cache_write_tokens: Some(16),
        latency_ms: Some(789),
        upstream_request_id: None,
    });
    let activity_json = serde_json::to_value(ActivitySummary {
        id: "activity-a".into(),
        created_at: "2026-08-13T00:00:00Z".into(),
        protocol_in: None,
        protocol_upstream: None,
        endpoint_name: None,
        provider_name: None,
        model_requested: Some("assistant".into()),
        model_requested_display_name: Some("Assistant".into()),
        model_upstream: Some("deepseek-chat".into()),
        model_upstream_display_name: Some("DeepSeek Chat".into()),
        status: "success".into(),
        http_status: Some(200),
        error_code: None,
        error_message: None,
        input_tokens: None,
        output_tokens: None,
        is_streaming: None,
        first_token_ms: None,
        cache_read_tokens: None,
        cache_write_tokens: None,
        latency_ms: None,
        upstream_request_id: None,
    })
    .unwrap();
    assert_eq!(activity_json["model_requested"], "assistant");
    assert_eq!(activity_json["model_requested_display_name"], "Assistant");
    assert_eq!(activity_json["model_upstream"], "deepseek-chat");
    assert_eq!(
        activity_json["model_upstream_display_name"],
        "DeepSeek Chat"
    );
    let model_stats = ModelStatsSummary {
        model_requested: Some("assistant".into()),
        model_requested_display_name: Some("Assistant".into()),
        total_requests: 12,
        successful_requests: 10,
        failed_requests: 2,
        input_tokens: 123,
        output_tokens: 456,
        average_latency_ms: Some(789.0),
    };
    assert_json_round_trip(model_stats.clone());
    let model_stats_json = serde_json::to_value(model_stats).unwrap();
    assert_eq!(model_stats_json["model_requested"], "assistant");
    assert_eq!(
        model_stats_json["model_requested_display_name"],
        "Assistant"
    );
    assert!(model_stats_json.get("estimated_cost").is_none());
    let provider_stats = ProviderStatsSummary {
        provider_type: Some("deepseek".into()),
        provider_name: Some("DeepSeek".into()),
        total_requests: 12,
        successful_requests: 10,
        failed_requests: 2,
        input_tokens: 123,
        output_tokens: 456,
        average_latency_ms: Some(789.0),
        average_first_token_ms: None,
    };
    assert_json_round_trip(provider_stats.clone());
    assert!(serde_json::to_value(provider_stats)
        .unwrap()
        .get("estimated_cost")
        .is_none());
    assert_eq!(
        serde_json::to_value(LeaderboardMetric::TotalTokens).unwrap(),
        "total_tokens"
    );
    assert_json_round_trip(UserLeaderboardEntry {
        rank: 1,
        identity_id: "identity-a".into(),
        display_name: "研发一组".into(),
        activity_count: 12,
        total_tokens: 5_678,
        successful_activities: 10,
        success_rate: 10.0 / 12.0,
    });
}

#[test]
fn identity_credential_dtos_round_trip_without_server_issued_secret() {
    let request = CreateIdentityRequest {
        machine_id: "machine-a".into(),
        account_sid: "S-1-5-21-100".into(),
        credential: "client-generated-credential".into(),
        display_name: None,
        computer_domain: None,
    };
    let rotate = RotateCredentialRequest {
        new_credential: "next-client-credential".into(),
    };

    assert_eq!(
        serde_json::to_value(request).unwrap()["credential"],
        "client-generated-credential"
    );
    assert_eq!(
        serde_json::to_value(rotate).unwrap()["new_credential"],
        "next-client-credential"
    );
    assert!(serde_json::to_value(CreateIdentityResponse {
        identity_id: "identity-a".into(),
        created: false,
    })
    .unwrap()
    .get("credential")
    .is_none());
}

#[test]
fn identity_registration_tolerates_clients_without_a_computer_domain() {
    let request: CreateIdentityRequest = serde_json::from_value(serde_json::json!({
        "machine_id": "machine-a",
        "account_sid": "S-1-5-21-100",
        "credential": "client-generated-credential",
        "display_name": null
    }))
    .expect("older clients do not report a computer domain");

    assert_eq!(request.computer_domain, None);
    assert_eq!(
        serde_json::to_value(CreateIdentityRequest {
            computer_domain: Some("corp.example.com".into()),
            ..request
        })
        .unwrap()["computer_domain"],
        "corp.example.com"
    );
}

#[test]
fn provider_operation_dtos_round_trip() {
    assert_json_round_trip(TestProviderProtocolRequest {
        protocol: "openai".into(),
        model: Some("deepseek-chat".into()),
    });
    assert_json_round_trip(ProviderOperationResponse {
        ok: false,
        protocol: Some("openai".into()),
        latency_ms: Some(42),
        first_token_ms: None,
        error_code: Some("upstream_connect".into()),
        error: Some("upstream connect failed".into()),
    });
}

#[test]
fn protocol_error_codes_are_all_registered_and_stable() {
    let mut seen = std::collections::BTreeSet::new();

    for &code in ProtocolErrorCode::ALL {
        let stable = code.as_str();

        assert!(
            seen.insert(stable),
            "duplicate protocol error code: {stable}"
        );
        assert_eq!(serde_json::to_value(code).unwrap(), stable);
        assert_eq!(
            serde_json::from_value::<ProtocolErrorCode>(stable.into()).unwrap(),
            code
        );
    }

    assert_eq!(seen.len(), ProtocolErrorCode::ALL.len());
    assert_eq!(
        ProtocolErrorCode::IdentityAlreadyRegistered.as_str(),
        "identity_already_registered"
    );
}

#[test]
fn v1_error_codes_are_all_registered_and_stable() {
    let mut seen = std::collections::BTreeSet::new();

    for &code in prelay_protocol::V1ErrorCode::ALL {
        let stable = code.as_str();

        assert!(seen.insert(stable), "duplicate v1 error code: {stable}");
        assert_eq!(serde_json::to_value(code).unwrap(), stable);
        assert_eq!(
            serde_json::from_value::<prelay_protocol::V1ErrorCode>(stable.into()).unwrap(),
            code
        );
    }

    assert_eq!(seen.len(), prelay_protocol::V1ErrorCode::ALL.len());
    assert_eq!(
        prelay_protocol::V1ErrorCode::SharedQuotaExhausted.as_str(),
        "shared_quota_exhausted"
    );
}

#[test]
fn activity_error_codes_are_all_registered_and_unique() {
    let mut seen = std::collections::BTreeSet::new();

    for &code in ActivityErrorCode::ALL {
        assert!(seen.insert(code), "duplicate activity error code: {code}");
    }

    assert_eq!(seen.len(), ActivityErrorCode::ALL.len());
}

#[test]
fn endpoint_model_input_rejects_custom_public_model_name() {
    let custom_name = serde_json::json!({
        "provider_id": "provider-a",
        "upstream_model": "upstream-model",
        "modelName": "custom-public-name"
    });
    assert!(serde_json::from_value::<EndpointModelInput>(custom_name).is_err());

    let input = EndpointModelInput {
        provider_id: "provider-a".into(),
        upstream_model: "upstream-model".into(),
    };
    assert_json_round_trip(input);
}

#[test]
fn provider_visibility_uses_stable_values() {
    assert_eq!(
        serde_json::to_value(ProviderVisibility::Private).unwrap(),
        "private"
    );
    assert_eq!(
        serde_json::to_value(ProviderVisibility::Selected).unwrap(),
        "selected"
    );
    assert_eq!(
        serde_json::to_value(ProviderVisibility::All).unwrap(),
        "all"
    );
    assert_eq!(
        serde_json::from_value::<ProviderVisibility>("selected".into()).unwrap(),
        ProviderVisibility::Selected
    );
    assert!(serde_json::from_value::<ProviderVisibility>("invalid".into()).is_err());
}

#[test]
fn provider_sharing_dtos_round_trip_quota_shares() {
    let request = UpdateProviderSharingRequest {
        visibility: ProviderVisibility::Selected,
        users: vec![
            ProviderSharingUserInput {
                identity_id: "identity-b".into(),
            },
            ProviderSharingUserInput {
                identity_id: "identity-c".into(),
            },
        ],
        quota: Some(ShareQuotaRule {
            amount: 100_000_000,
            accumulate: ShareQuotaAccumulate::Week,
        }),
        output_tokens_per_second: ShareOutputTokensPerSecondUpdate::Limited(240),
    };
    let response = ProviderSharingResponse {
        visibility: ProviderVisibility::Selected,
        users: vec![ProviderSharingUserResponse {
            identity_id: "identity-b".into(),
            display_name: "研发二组".into(),
        }],
        quota: None,
        output_tokens_per_second: Some(240),
    };

    assert_json_round_trip(request.clone());
    assert_json_round_trip(response.clone());
    assert_eq!(
        serde_json::to_value(request).unwrap(),
        serde_json::json!({
            "visibility": "selected",
            "users": [
                { "identity_id": "identity-b" },
                { "identity_id": "identity-c" }
            ],
            "quota": {
                "amount": 100000000,
                "accumulate": "week"
            },
            "output_tokens_per_second": 240
        })
    );
    assert_eq!(
        serde_json::to_value(response).unwrap(),
        serde_json::json!({
            "visibility": "selected",
            "users": [{
                "identity_id": "identity-b",
                "display_name": "研发二组"
            }],
            "quota": null,
            "output_tokens_per_second": 240
        })
    );
}

#[test]
fn provider_sharing_output_rate_preserves_clears_and_sets() {
    let base = serde_json::json!({
        "visibility": "all",
        "users": [],
        "quota": null
    });

    let unchanged: UpdateProviderSharingRequest =
        serde_json::from_value(base.clone()).expect("missing speed is valid");
    assert_eq!(
        unchanged.output_tokens_per_second,
        ShareOutputTokensPerSecondUpdate::Unchanged
    );
    assert_eq!(serde_json::to_value(unchanged).unwrap(), base);

    for value in [serde_json::Value::Null, serde_json::json!(0)] {
        let mut payload = base.clone();
        payload["output_tokens_per_second"] = value;
        let cleared: UpdateProviderSharingRequest =
            serde_json::from_value(payload).expect("null and zero clear the speed");
        assert_eq!(
            cleared.output_tokens_per_second,
            ShareOutputTokensPerSecondUpdate::Unlimited
        );
        assert_eq!(
            serde_json::to_value(cleared).unwrap()["output_tokens_per_second"],
            serde_json::Value::Null
        );
    }

    let mut payload = base.clone();
    payload["output_tokens_per_second"] = serde_json::json!(240);
    let limited: UpdateProviderSharingRequest =
        serde_json::from_value(payload).expect("a positive rate is valid");
    assert_eq!(
        limited.output_tokens_per_second,
        ShareOutputTokensPerSecondUpdate::Limited(240)
    );
    assert_eq!(
        serde_json::to_value(limited).unwrap()["output_tokens_per_second"],
        serde_json::json!(240)
    );

    for value in [serde_json::json!(-1), serde_json::json!(1.5)] {
        let mut payload = base.clone();
        payload["output_tokens_per_second"] = value;
        assert!(serde_json::from_value::<UpdateProviderSharingRequest>(payload).is_err());
    }
}

#[test]
fn provider_sharing_response_represents_unlimited_output_rate_as_null() {
    let response = ProviderSharingResponse {
        visibility: ProviderVisibility::Private,
        users: Vec::new(),
        quota: None,
        output_tokens_per_second: None,
    };

    assert_json_round_trip(response.clone());
    assert_eq!(
        serde_json::to_value(response).unwrap()["output_tokens_per_second"],
        serde_json::Value::Null
    );
}

#[test]
fn provider_sharing_accepts_all_visibility_with_empty_users() {
    let request = UpdateProviderSharingRequest {
        visibility: ProviderVisibility::All,
        users: Vec::new(),
        quota: None,
        output_tokens_per_second: ShareOutputTokensPerSecondUpdate::Unchanged,
    };

    assert_json_round_trip(request.clone());
    assert_eq!(
        serde_json::to_value(request).unwrap(),
        serde_json::json!({
            "visibility": "all",
            "users": [],
            "quota": null
        })
    );
}

#[test]
fn provider_quota_response_carries_windows_and_balance() {
    let response = ProviderQuotaResponse {
        provider_id: "provider-a".into(),
        owner_identity_id: "identity-a".into(),
        owner_display_name: "研发一组".into(),
        mode: ProviderQuotaMode::Own,
        quota: ProviderQuota {
            plan: Some("Pro".into()),
            windows: vec![QuotaWindow {
                kind: QuotaWindowKind::Rolling,
                span_secs: Some(5 * 60 * 60),
                used_percent: 37.5,
                resets_at: Some("2026-11-17T15:00:00+08:00".into()),
                remaining: Some(1200.0),
                limit: Some(3000.0),
                unit: Some(QuotaUnit::Requests),
                display: Some("1.2k / 3k".into()),
            }],
            balance: Some(QuotaBalance {
                parts: vec![QuotaBalancePart {
                    currency: "CNY".into(),
                    amount: "128.40".into(),
                }],
                available: true,
            }),
            error: None,
            read_at: Some("2026-11-17T10:00:00+00:00".into()),
            stale: false,
        },
        updated_at: Some("2026-11-17T10:00:00+00:00".into()),
    };
    assert_json_round_trip(response.clone());
    let json = serde_json::to_value(response).unwrap();
    assert_eq!(json["mode"], "own");
    assert_eq!(json["quota"]["plan"], "Pro");
    assert_eq!(json["quota"]["windows"][0]["kind"], "rolling");
    assert_eq!(json["quota"]["windows"][0]["unit"], "requests");
    assert_eq!(json["quota"]["windows"][0]["used_percent"], 37.5);
    assert!(json["quota"]["windows"][0].get("label").is_none());
    assert!(json["quota"]["windows"][0].get("aside").is_none());
    assert!(json["quota"]["balance"].get("text").is_none());
    assert!(json["quota"].get("kind").is_none());

    let error = ProviderQuota {
        plan: None,
        windows: Vec::new(),
        balance: None,
        error: Some(QuotaError {
            code: QuotaErrorCode::Unconfigured,
            message: "缺少组织上下文".into(),
        }),
        read_at: None,
        stale: true,
    };
    let json = serde_json::to_value(error).unwrap();
    assert_eq!(json["error"]["code"], "unconfigured");
    assert_eq!(json["stale"], true);
    assert!(json.get("windows").is_none());
    assert!(json.get("balance").is_none());
}

#[test]
fn quota_windows_carry_semantic_kinds() {
    let window = QuotaWindow {
        kind: QuotaWindowKind::Month,
        span_secs: None,
        used_percent: 42.0,
        resets_at: Some("2026-12-01T00:00:00+08:00".into()),
        remaining: Some(58.0),
        limit: Some(100.0),
        unit: Some(QuotaUnit::Tokens),
        display: None,
    };
    let value = serde_json::to_value(&window).unwrap();
    assert_eq!(value["kind"], "month");
    assert_eq!(value["unit"], "tokens");
    assert!(value.get("label").is_none());
    assert!(value.get("aside").is_none());
    assert!(value.get("pool").is_none());
    let back: QuotaWindow = serde_json::from_value(value).unwrap();
    assert_eq!(back, window);
}

#[test]
fn quota_windows_allow_percentage_only() {
    let value = serde_json::json!({
        "kind": "rolling",
        "span_secs": 18000,
        "used_percent": 12.5
    });
    let window: QuotaWindow = serde_json::from_value(value).unwrap();
    assert_eq!(window.kind, QuotaWindowKind::Rolling);
    assert!(window.remaining.is_none());
    assert!(window.limit.is_none());
    assert!(window.unit.is_none());
}

#[test]
fn provider_read_model_shares_one_shape_across_list_and_edit() {
    let provider = ProviderResponse {
        id: "provider-a".into(),
        name: "DeepSeek".into(),
        provider_type: "openai_compatible".into(),
        deprecated: false,
        base_url: "https://api.deepseek.com".into(),
        capabilities: capabilities(),
        upstream_protocols: vec!["openai".into()],
        models: Vec::new(),
        created_at: "2026-08-13T00:00:00Z".into(),
        owner_identity_id: "identity-a".into(),
        owner_display_name: "研发一组".into(),
        visibility: ProviderVisibility::All,
        credential: None,
    };

    assert_json_round_trip(provider.clone());
    let json = serde_json::to_value(&provider).unwrap();
    assert_eq!(json["owner_identity_id"], "identity-a");
    assert_eq!(json["owner_display_name"], "研发一组");
    assert!(json.get("owner").is_none());
    assert_eq!(json["visibility"], "all");
    assert!(json.get("can_manage").is_none());
    assert!(json.get("selected_identity_ids").is_none());
    assert!(json["credential"].is_null());
    assert!(json.get("api_key").is_none());
    assert!(json.get("api_key_masked").is_none());

    let editable = ProviderResponse {
        credential: Some(ProviderCredential {
            api_key: "sk-test".into(),
            api_key_masked: "********".into(),
        }),
        ..provider
    };
    assert_json_round_trip(editable.clone());
    let json = serde_json::to_value(editable).unwrap();
    assert_eq!(json["credential"]["api_key"], "sk-test");
    assert_eq!(json["credential"]["api_key_masked"], "********");
}

#[test]
fn provider_usage_response_contains_total_and_user_counters() {
    let usage = ProviderUsageResponse {
        total_requests: 12,
        input_tokens: 123,
        output_tokens: 456,
        total_tokens: 579,
        latest_used_at: Some("2026-09-08T00:00:00Z".into()),
        users: vec![ProviderUsageUser {
            identity_id: "identity-b".into(),
            display_name: "研发二组".into(),
            request_count: 4,
            input_tokens: 40,
            output_tokens: 50,
            total_tokens: 90,
            latest_used_at: Some("2026-09-07T00:00:00Z".into()),
        }],
    };

    assert_json_round_trip(usage.clone());
    let json = serde_json::to_value(usage).unwrap();
    assert_eq!(json["total_requests"], 12);
    assert_eq!(json["total_tokens"], 579);
    assert_eq!(json["users"][0]["display_name"], "研发二组");
    assert!(json.get("api_key").is_none());
    assert!(json.get("credential").is_none());
    assert!(json.get("endpoint_token").is_none());
}

#[test]
fn identity_directory_entry_contains_only_display_fields() {
    let entry = prelay_protocol::IdentityDirectoryEntry {
        identity_id: "identity-b".into(),
        display_name: "研发二组".into(),
    };

    assert_json_round_trip(entry.clone());
    let json = serde_json::to_value(entry).unwrap();
    assert_eq!(
        json,
        serde_json::json!({
            "identity_id": "identity-b",
            "display_name": "研发二组"
        })
    );
}

#[test]
fn provider_sharing_error_codes_are_stable() {
    let codes = [
        (
            ProtocolErrorCode::InvalidProviderSharing,
            "invalid_provider_sharing",
        ),
        (
            ProtocolErrorCode::ProviderSharingNotAllowed,
            "provider_sharing_not_allowed",
        ),
        (
            ProtocolErrorCode::ProviderNotVisible,
            "provider_not_visible",
        ),
        (ProtocolErrorCode::ProviderNotUsable, "provider_not_usable"),
        (
            ProtocolErrorCode::ProviderRouteUnavailable,
            "provider_route_unavailable",
        ),
    ];

    for (code, expected) in codes {
        assert_eq!(code.as_str(), expected);
        assert_eq!(serde_json::to_value(code).unwrap(), expected);
        assert_eq!(
            serde_json::from_value::<ProtocolErrorCode>(expected.into()).unwrap(),
            code
        );
    }
}
