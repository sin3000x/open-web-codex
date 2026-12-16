use super::*;

fn cloud_config_bundle_load_error(err: &std::io::Error) -> Option<&CloudConfigBundleLoadError> {
    let mut current: Option<&(dyn std::error::Error + 'static)> = err
        .get_ref()
        .map(|source| source as &(dyn std::error::Error + 'static));
    while let Some(source) = current {
        if let Some(cloud_error) = source.downcast_ref::<CloudConfigBundleLoadError>() {
            return Some(cloud_error);
        }
        current = source.source();
    }
    None
}

pub(super) fn config_load_error(err: &std::io::Error) -> JSONRPCErrorError {
    config_load_error_for("config_load", err)
}

pub(super) fn config_load_error_for(
    operation: &'static str,
    err: &std::io::Error,
) -> JSONRPCErrorError {
    let cloud_error = cloud_config_bundle_load_error(err);
    tracing::warn!(
        operation,
        reason = if cloud_error.is_some() {
            "cloudConfigBundle"
        } else {
            "configLoad"
        },
        error_code = ?cloud_error.map(CloudConfigBundleLoadError::code),
        status_code = ?cloud_error.and_then(CloudConfigBundleLoadError::status_code),
        io_kind = ?err.kind(),
        error = %err,
        "failed to load configuration for app-server request"
    );
    let data = cloud_error.map(|cloud_error| {
        let mut data = serde_json::json!({
            "reason": "cloudConfigBundle",
            "errorCode": format!("{:?}", cloud_error.code()),
            "detail": cloud_error.to_string(),
        });
        if let Some(status_code) = cloud_error.status_code() {
            data["statusCode"] = serde_json::json!(status_code);
        }
        if cloud_error.code() == CloudConfigBundleLoadErrorCode::Auth {
            data["action"] = serde_json::json!("relogin");
        }
        data
    });

    let mut error = invalid_request(format!("failed to load configuration: {err}"));
    error.data = data;
    error
}
