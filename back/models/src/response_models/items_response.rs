use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ItemsResponse<T> {
    pub items: Vec<T>,
    pub message: String,
    pub success: bool,
}
