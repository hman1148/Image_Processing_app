use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct ItemResponse<T> {
    pub item: T,
    pub message: String,
    pub success: bool,
}
