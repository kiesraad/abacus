use chrono::Utc;
use serde::Serialize;
use sqlx::SqliteConnection;

use crate::{
    APIError,
    domain::{
        file::{File, GeneratedFile},
        report::input::ResultsInputData,
    },
    infra::audit_log::{AsAuditEvent, AuditEventLevel, AuditEventType, AuditService},
    repository::file_repo,
    service::FileAuditData,
};

#[derive(Serialize)]
pub struct FileCreatedAuditData(pub FileAuditData);
impl AsAuditEvent for FileCreatedAuditData {
    const EVENT_TYPE: AuditEventType = AuditEventType::FileCreated;
    const EVENT_LEVEL: AuditEventLevel = AuditEventLevel::Success;
}

pub struct FileSaver<'a> {
    pub conn: &'a mut SqliteConnection,
    pub audit_service: &'a AuditService,
    pub input: &'a ResultsInputData,
}

impl FileSaver<'_> {
    pub async fn save(&mut self, generated_file: GeneratedFile) -> Result<File, APIError> {
        let file = file_repo::create(
            self.conn,
            self.input.committee_session.id,
            generated_file.file_type,
            generated_file.filename,
            &generated_file.content,
            generated_file.file_type.mime_type().into(),
            self.input.created_at.with_timezone(&Utc),
        )
        .await?;

        self.audit_service
            .log(self.conn, &FileCreatedAuditData(file.clone().into()), None)
            .await?;
        Ok(file)
    }
}
