use shared::UserProfileResponse;

const STORAGE_KEY: &str = "keprimove_user_session";
const LEGACY_STORAGE_KEY: &str = "keprimove_admin_session";

pub fn save_user_session(user: &UserProfileResponse) {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.remove_item(LEGACY_STORAGE_KEY);
            if let Ok(serialized) = serde_json::to_string(user) {
                let _ = storage.set_item(STORAGE_KEY, &serialized);
            }
        }
    }
}

pub fn get_user_session() -> Option<UserProfileResponse> {
    let window = web_sys::window()?;
    let storage = window.local_storage().ok()??;
    let data = storage.get_item(STORAGE_KEY).ok()??;
    serde_json::from_str::<UserProfileResponse>(&data).ok()
}

pub fn clear_user_session() {
    if let Some(window) = web_sys::window() {
        if let Ok(Some(storage)) = window.local_storage() {
            let _ = storage.remove_item(STORAGE_KEY);
            let _ = storage.remove_item(LEGACY_STORAGE_KEY);
        }
    }
}
