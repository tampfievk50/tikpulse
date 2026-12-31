use std::sync::Arc;

use tikpulse_domain::port::input::AlertPort::AlertPort;
use tikpulse_domain::port::input::IngestionPort::IngestionPort;
use tikpulse_domain::port::input::KanbanPort::KanbanPort;
use tikpulse_domain::port::input::ProductPort::ProductPort;
use tikpulse_domain::port::input::ScorePort::ScorePort;
use tikpulse_domain::port::input::ScriptPort::ScriptPort;

pub struct AppState {
    pub product_service: Arc<dyn ProductPort>,
    pub score_service: Arc<dyn ScorePort>,
    pub ingestion_service: Arc<dyn IngestionPort>,
    pub alert_service: Arc<dyn AlertPort>,
    pub script_service: Arc<dyn ScriptPort>,
    pub kanban_service: Arc<dyn KanbanPort>,
}
