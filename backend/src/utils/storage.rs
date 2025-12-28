use std::path::PathBuf;
use tokio::fs;
use uuid::Uuid;

use crate::error::{AppError, AppResult};

pub struct StorageService {
    base_path: PathBuf,
}

impl StorageService {
    pub fn new(base_path: &str) -> Self {
        Self {
            base_path: PathBuf::from(base_path),
        }
    }

    pub async fn init(&self) -> AppResult<()> {
        fs::create_dir_all(&self.base_path).await.map_err(|e| {
            AppError::Internal(format!("Failed to create storage directory: {}", e))
        })?;

        // Create subdirectories
        let subdirs = ["images", "photos", "temp"];
        for subdir in subdirs {
            fs::create_dir_all(self.base_path.join(subdir))
                .await
                .map_err(|e| {
                    AppError::Internal(format!("Failed to create {} directory: {}", subdir, e))
                })?;
        }

        Ok(())
    }

    pub async fn save_file(
        &self,
        category: &str,
        tenant_id: Uuid,
        data: &[u8],
        extension: &str,
    ) -> AppResult<String> {
        let filename = format!("{}_{}.{}", tenant_id, Uuid::new_v4(), extension);
        let tenant_dir = self.base_path.join(category).join(tenant_id.to_string());

        fs::create_dir_all(&tenant_dir)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to create tenant directory: {}", e)))?;

        let file_path = tenant_dir.join(&filename);

        fs::write(&file_path, data)
            .await
            .map_err(|e| AppError::Internal(format!("Failed to save file: {}", e)))?;

        // Return relative path
        Ok(format!("{}/{}/{}", category, tenant_id, filename))
    }

    pub async fn delete_file(&self, relative_path: &str) -> AppResult<()> {
        let file_path = self.base_path.join(relative_path);

        if file_path.exists() {
            fs::remove_file(&file_path)
                .await
                .map_err(|e| AppError::Internal(format!("Failed to delete file: {}", e)))?;
        }

        Ok(())
    }

    pub async fn get_file(&self, relative_path: &str) -> AppResult<Vec<u8>> {
        let file_path = self.base_path.join(relative_path);

        fs::read(&file_path)
            .await
            .map_err(|e| AppError::NotFound(format!("File not found: {}", e)))
    }

    pub fn get_full_path(&self, relative_path: &str) -> PathBuf {
        self.base_path.join(relative_path)
    }
}
