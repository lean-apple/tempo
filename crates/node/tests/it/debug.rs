use alloy::providers::{Provider, ProviderBuilder};
use reth_rpc_builder::RpcModuleSelection;
use std::sync::Arc;

use crate::utils::{TestNodeBuilder, tempo_test_setup};

/// `debug_clearTxpool` empties the pool for any caller, so it is served over HTTP only in `--dev`.
#[tokio::test(flavor = "multi_thread")]
async fn test_debug_clear_txpool_over_http_only_in_dev() -> eyre::Result<()> {
    reth_tracing::init_test_tracing();

    let chain_spec = Arc::new(TestNodeBuilder::new().build_chain_spec()?);
    for dev in [false, true] {
        let (node, _) = tempo_test_setup(1, chain_spec.clone())
            .with_dev_mode(dev)
            .with_rpc_modifier(|rpc| {
                rpc.with_http_api("debug".parse::<RpcModuleSelection>().unwrap())
            })
            .build_single()
            .await?;
        let provider = ProviderBuilder::new().connect_http(node.rpc_url());
        let result = provider
            .raw_request::<_, serde_json::Value>("debug_clearTxpool".into(), ())
            .await;

        if dev {
            assert_eq!(result?, serde_json::Value::Null);
        } else {
            let err = result.unwrap_err();
            let payload = err.as_error_resp().expect("json-rpc error response");
            assert_eq!(
                (payload.code, payload.message.as_ref()),
                (-32601, "Method not found")
            );
        }
    }

    Ok(())
}
