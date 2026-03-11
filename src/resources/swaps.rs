use std::sync::Arc;

use crate::error::FlowResult;
use crate::http::HttpClient;
use crate::resources::invoices::list_to_map;
use crate::types::*;

pub struct SwapService {
    pub(crate) http: Arc<HttpClient>,
}

impl SwapService {
    pub async fn quote(&self, params: SwapParams) -> FlowResult<SwapQuote> {
        let data = self.http.post("/swaps/quote", Some(&params)).await?;
        Ok(serde_json::from_slice(&data).map_err(|e| crate::error::FlowError::Other(e.to_string()))?)
    }

    pub async fn create(&self, params: SwapParams) -> FlowResult<Swap> {
        let data = self.http.post("/swaps", Some(&params)).await?;
        Ok(serde_json::from_slice(&data).map_err(|e| crate::error::FlowError::Other(e.to_string()))?)
    }

    pub async fn get(&self, id: &str) -> FlowResult<Swap> {
        let data = self.http.get(&format!("/swaps/{}", id), None).await?;
        Ok(serde_json::from_slice(&data).map_err(|e| crate::error::FlowError::Other(e.to_string()))?)
    }

    pub async fn list(&self, params: Option<&ListParams>) -> FlowResult<PaginatedList<Swap>> {
        let map = params.map(list_to_map);
        let data = self.http.get("/swaps", map.as_ref()).await?;
        Ok(serde_json::from_slice(&data).map_err(|e| crate::error::FlowError::Other(e.to_string()))?)
    }
}
