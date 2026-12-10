
use laravel::model::{model, BelongsTo, HasMany};
use laravel::time::Timestamp;

use crate::models::{TrackingEvent, User};

#[model]
pub struct Parcel {
    pub id: u64,
    pub user_id: u64,
    pub tracking_code: String,
    pub receiver_name: String,
    pub receiver_email: String,
    pub destination: String,

    #[default]
    pub status: String,

    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,

    #[has_many]
    pub events: HasMany<TrackingEvent>,
}
