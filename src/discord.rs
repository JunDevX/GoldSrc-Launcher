use crate::model::{weapon_label, ScreenshotInfo, APP_NAME, APP_VERSION};
use std::fs;
use std::path::Path;
use std::time::Duration;

const DISCORD_COLOR: u32 = 0x7A1F3D;

fn agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(25))
        .build()
}

fn attachment_name() -> String {
    format!("goldshot-{}.png", chrono::Utc::now().timestamp_millis())
}

fn build_payload(info: &ScreenshotInfo, attachment: &str) -> serde_json::Value {
    let mut fields = vec![
        serde_json::json!({"name": "Игра", "value": info.game.label(), "inline": true}),
        serde_json::json!({"name": "Событие", "value": info.title, "inline": true}),
    ];
    if let Some(w) = &info.weapon {
        fields
            .push(serde_json::json!({"name": "Оружие", "value": weapon_label(w), "inline": true}));
    }
    if let Some(killer) = &info.killer {
        fields.push(serde_json::json!({"name": "Игрок", "value": killer, "inline": true}));
    }
    if let Some(map) = &info.map {
        fields.push(serde_json::json!({"name": "Карта", "value": map, "inline": true}));
    }
    fields.push(serde_json::json!({"name": "Источник", "value": info.source, "inline": true}));
    fields.push(serde_json::json!({"name": "Время", "value": info.time, "inline": true}));

    serde_json::json!({
        "username": APP_NAME,
        "allowed_mentions": {"parse": []},
        "embeds": [{
            "title": format!("Новый фрагмент · {}", info.game.full_label()),
            "description": format!("**{}**", info.title),
            "color": DISCORD_COLOR,
            "fields": fields,
            "image": {"url": format!("attachment://{attachment}")},
            "footer": {"text": format!("{} v{} · BETA", APP_NAME, APP_VERSION)},
            "timestamp": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
        }]
    })
}

fn build_multipart(boundary: &str, payload: &str, filename: &str, bytes: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(bytes.len() + payload.len() + 512);
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"payload_json\"\r\nContent-Type: application/json; charset=utf-8\r\n\r\n{payload}\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"files[0]\"; filename=\"{filename}\"\r\nContent-Type: image/png\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(bytes);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

pub fn send_screenshot(
    webhooks: &[String],
    info: &ScreenshotInfo,
    path: &Path,
) -> Result<(), String> {
    if webhooks.is_empty() {
        return Err("вебхуки не найдены".to_string());
    }
    let image_bytes = fs::read(path).map_err(|e| format!("не удалось прочитать скриншот: {e}"))?;
    let attachment = attachment_name();
    let payload = build_payload(info, &attachment);
    let payload_str = serde_json::to_string(&payload).map_err(|e| e.to_string())?;

    let agent = agent();
    let mut last_err = "неизвестная ошибка".to_string();
    for url in webhooks {
        let boundary = format!(
            "----GoldSrcLauncher{}",
            chrono::Utc::now().timestamp_millis()
        );
        let body = build_multipart(&boundary, &payload_str, &attachment, &image_bytes);
        let resp = agent
            .post(url)
            .set(
                "Content-Type",
                &format!("multipart/form-data; boundary={boundary}"),
            )
            .set("User-Agent", "GoldSrcLauncher/0.1")
            .send_bytes(&body);
        match resp {
            Ok(r) if (200..300).contains(&r.status()) => return Ok(()),
            Ok(r) => last_err = format!("HTTP {}", r.status()),
            Err(ureq::Error::Status(code, _)) => last_err = format!("HTTP {code}"),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

pub fn send_test(webhooks: &[String]) -> Result<(), String> {
    if webhooks.is_empty() {
        return Err("вебхуки не найдены".to_string());
    }
    let payload = serde_json::json!({
        "username": APP_NAME,
        "allowed_mentions": {"parse": []},
        "embeds": [{
            "title": "GoldSrc Launcher подключён",
            "description": "Тестовое сообщение через вебхук. Скриншоты фрагментов будут приходить в таком же блоке.",
            "color": DISCORD_COLOR,
            "footer": {"text": format!("{} v{} · BETA", APP_NAME, APP_VERSION)},
            "timestamp": chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
        }]
    });
    let agent = agent();
    let mut last_err = "неизвестная ошибка".to_string();
    for url in webhooks {
        match agent
            .post(url)
            .set("User-Agent", "GoldSrcLauncher/0.1")
            .send_json(payload.clone())
        {
            Ok(r) if (200..300).contains(&r.status()) => return Ok(()),
            Ok(r) => last_err = format!("HTTP {}", r.status()),
            Err(ureq::Error::Status(code, _)) => last_err = format!("HTTP {code}"),
            Err(e) => last_err = e.to_string(),
        }
    }
    Err(last_err)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multipart_contains_payload_and_file() {
        let boundary = "test-boundary";
        let body = build_multipart(boundary, "{}", "shot.png", b"abc");
        let text = String::from_utf8_lossy(&body);
        assert!(text.contains("name=\"payload_json\""));
        assert!(text.contains("name=\"files[0]\""));
        assert!(text.contains("abc"));
    }
}
