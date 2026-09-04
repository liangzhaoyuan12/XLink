// 1.3
// 生成设备UUID，配合get_device_token接口使用
use uuid::Uuid;
use crate::db::{db_insert::db_insert, db_select::db_select};
use tracing::{info, debug};

#[derive(Debug)]
pub struct UUID{
    pub uuid_device_id: String,
    pub uuid_serial_number: String,
}

pub async fn get_uuid() ->UUID {
    info!("get_uuid: entering");
    
    let mut uuid_structure = UUID {
        uuid_device_id: String::new(),
        uuid_serial_number: String::new(),
    };

    if let Ok(config) = db_select("uuid_device_id").await {
        debug!("get_uuid: uuid_device_id loaded from database");
        uuid_structure.uuid_device_id = config.value;
    } else {
        uuid_structure.uuid_device_id = Uuid::new_v4().to_string();
        info!("get_uuid: generating new uuid_device_id");
        db_insert("uuid_device_id", &uuid_structure.uuid_device_id).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save uuid_device_id"));
    }
    if let Ok(config) = db_select("uuid_serial_number").await {
        debug!("get_uuid: uuid_serial_number loaded from database");
        uuid_structure.uuid_serial_number = config.value;
    } else {
        uuid_structure.uuid_serial_number = Uuid::new_v4().to_string();
        info!("get_uuid: generating new uuid_serial_number");
        db_insert("uuid_serial_number", &uuid_structure.uuid_serial_number).await.unwrap_or_else(|e| tracing::error!(error = %e, "Failed to save uuid_serial_number"));
    }
    debug!(device_id = %uuid_structure.uuid_device_id, serial_number = %uuid_structure.uuid_serial_number, "get_uuid: returning UUID structure");
    return uuid_structure;
}