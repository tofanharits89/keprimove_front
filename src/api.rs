use gloo_net::http::Request;
use serde::Deserialize;
use shared::{
    ActivityListItem, AthleteResponse, AuthResponse, DashboardSummary, LeaderboardEntry,
    LoginRequest, RegisterRequest, TagResponse, UserProfileResponse, VerifyEmailResponse,
};

const API_BASE: &str = "http://localhost:3007/api";

#[derive(Deserialize)]
struct ApiErrorBody {
    error: Option<String>,
    message: Option<String>,
}

async fn extract_error(res: gloo_net::http::Response) -> String {
    if let Ok(err_body) = res.json::<ApiErrorBody>().await {
        if let Some(msg) = err_body.error.or(err_body.message) {
            return msg;
        }
    }
    format!("HTTP Error {}", res.status())
}

fn encode_qs_val(val: &str) -> String {
    val.replace('%', "%25")
        .replace('#', "%23")
        .replace('&', "%26")
        .replace('+', "%2B")
        .replace(' ', "%20")
}

fn build_filter_qs(month: &str, tag_id: &str, sport_type: &str) -> String {
    let mut params = Vec::new();
    if !month.is_empty() {
        params.push(format!("month={}", encode_qs_val(month)));
    }
    if !tag_id.is_empty() && tag_id != "all" {
        params.push(format!("tag_id={}", encode_qs_val(tag_id)));
    }
    if !sport_type.is_empty() && sport_type != "all" {
        params.push(format!("sport_type={}", encode_qs_val(sport_type)));
    }
    if params.is_empty() {
        String::new()
    } else {
        format!("?{}", params.join("&"))
    }
}

pub fn leaderboard_export_url(month: &str, tag_id: &str, sport_type: &str) -> String {
    let qs = build_filter_qs(month, tag_id, sport_type);
    format!("{}/dashboard/leaderboard/export{}", API_BASE, qs)
}

pub fn activities_export_url(month: &str, tag_id: &str, sport_type: &str) -> String {
    let qs = build_filter_qs(month, tag_id, sport_type);
    format!("{}/dashboard/activities/export{}", API_BASE, qs)
}

pub async fn fetch_dashboard_summary(
    month: &str,
    tag_id: &str,
    sport_type: &str,
) -> Result<DashboardSummary, String> {
    let qs = build_filter_qs(month, tag_id, sport_type);
    Request::get(&format!("{}/dashboard/summary{}", API_BASE, qs))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<DashboardSummary>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn fetch_activities(
    month: &str,
    tag_id: &str,
    sport_type: &str,
) -> Result<Vec<ActivityListItem>, String> {
    let qs = build_filter_qs(month, tag_id, sport_type);
    Request::get(&format!("{}/dashboard/activities{}", API_BASE, qs))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<ActivityListItem>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn fetch_leaderboard(
    month: &str,
    tag_id: &str,
    sport_type: &str,
) -> Result<Vec<LeaderboardEntry>, String> {
    let qs = build_filter_qs(month, tag_id, sport_type);
    Request::get(&format!("{}/dashboard/leaderboard{}", API_BASE, qs))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<LeaderboardEntry>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn fetch_tags() -> Result<Vec<TagResponse>, String> {
    Request::get(&format!("{}/tags", API_BASE))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<TagResponse>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn create_tag(tag_name: String, description: Option<String>) -> Result<TagResponse, String> {
    let payload = serde_json::json!({
        "tag_name": tag_name,
        "description": description
    });

    let res = Request::post(&format!("{}/tags", API_BASE))
        .json(&payload)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !res.ok() {
        return Err(extract_error(res).await);
    }

    res.json::<TagResponse>().await.map_err(|e| e.to_string())
}

pub async fn toggle_tag(tag_id: &str) -> Result<bool, String> {
    let res = Request::patch(&format!("{}/tags/{}/toggle", API_BASE, tag_id))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    Ok(res.ok())
}

pub async fn fetch_athletes() -> Result<Vec<AthleteResponse>, String> {
    Request::get(&format!("{}/athletes", API_BASE))
        .send()
        .await
        .map_err(|e| e.to_string())?
        .json::<Vec<AthleteResponse>>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn sync_athlete(athlete_id: &str) -> Result<String, String> {
    let res = Request::post(&format!("{}/athletes/{}/sync", API_BASE, athlete_id))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if res.ok() {
        if let Ok(body) = res.json::<ApiErrorBody>().await {
            if let Some(msg) = body.message {
                return Ok(msg);
            }
        }
        Ok("Sinkronisasi data Strava berhasil!".to_string())
    } else {
        Err(extract_error(res).await)
    }
}

pub async fn sync_all_athletes() -> Result<String, String> {
    let res = Request::post(&format!("{}/athletes/sync-all", API_BASE))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if res.ok() {
        if let Ok(body) = res.json::<ApiErrorBody>().await {
            if let Some(msg) = body.message {
                return Ok(msg);
            }
        }
        Ok("Sinkronisasi seluruh peserta Strava berhasil!".to_string())
    } else {
        Err(extract_error(res).await)
    }
}

pub async fn login_user(payload: &LoginRequest) -> Result<AuthResponse, String> {
    let res = Request::post(&format!("{}/auth/login", API_BASE))
        .json(payload)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !res.ok() {
        return Err(extract_error(res).await);
    }

    res.json::<AuthResponse>().await.map_err(|e| e.to_string())
}

pub async fn register_user(payload: &RegisterRequest) -> Result<AuthResponse, String> {
    let res = Request::post(&format!("{}/auth/register", API_BASE))
        .json(payload)
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !res.ok() {
        return Err(extract_error(res).await);
    }

    res.json::<AuthResponse>().await.map_err(|e| e.to_string())
}

pub async fn verify_email_token(token: &str) -> Result<VerifyEmailResponse, String> {
    let res = Request::get(&format!("{}/auth/verify-email?token={}", API_BASE, token))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !res.ok() {
        return Err(extract_error(res).await);
    }

    res.json::<VerifyEmailResponse>()
        .await
        .map_err(|e| e.to_string())
}

#[allow(dead_code)]
pub async fn fetch_me() -> Result<UserProfileResponse, String> {
    let res = Request::get(&format!("{}/auth/me", API_BASE))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !res.ok() {
        return Err(extract_error(res).await);
    }

    res.json::<UserProfileResponse>()
        .await
        .map_err(|e| e.to_string())
}

pub async fn logout_user() -> Result<(), String> {
    Request::post(&format!("{}/auth/logout", API_BASE))
        .send()
        .await
        .map_err(|e| e.to_string())?;
    Ok(())
}
