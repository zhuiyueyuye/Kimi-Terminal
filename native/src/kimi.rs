// Kimi Terminal 1.x interchange. Never open the original profile directory.
use crate::config::{AuthMethod, Secret, Session, SessionKind};
use anyhow::{bail, ensure, Result};
use serde_json::Value;
use std::collections::HashSet;

pub fn deliver(
    source: &str,
    target: &str,
    online: &HashSet<String>,
    blocked: &HashSet<String>,
) -> bool {
    target == source
        || (online.contains(source)
            && online.contains(target)
            && !blocked.contains(source)
            && !blocked.contains(target))
}

pub fn profiles(doc: &Value) -> Result<Vec<Session>> {
    ensure!(
        doc["schemaVersion"] == 2 && doc["containsSecrets"] == true,
        "需要 Kimi Terminal 1.x 导出的原生 JSON 文件"
    );
    let rows = doc["profiles"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("连接列表格式错误"))?;
    let mut out = Vec::new();
    for (i, p) in rows.iter().enumerate() {
        let n = i + 1;
        let field = |key: &str| p[key].as_str().unwrap_or("");
        let mut s = Session::new_empty();
        s.mcp_access = false;
        s.name = field("name").into();
        s.host = field("host").into();
        s.user = field("username").into();
        s.note = field("note").into();
        s.group = field("group").into();
        if !field("encoding").is_empty() {
            s.encoding = field("encoding").into();
        }
        ensure!(
            field("proxyProfileId").is_empty()
                && field("jumpProfileId").is_empty()
                && field("tunnelProfileId").is_empty()
                && p["jumpProfileIds"].as_array().is_none_or(|v| v.is_empty())
                && p["proxy"].is_null()
                && p["jumpHost"].is_null()
                && p["forwards"].as_array().is_none_or(|x| x.is_empty()),
            "第 {n} 项包含尚未适配的代理、跳板或转发，未导入此批次"
        );
        match field("type") {
            "ssh" | "telnet" => {
                s.port = u16::try_from(p["port"].as_u64().unwrap_or(0)).unwrap_or(0);
                if field("type") == "telnet" {
                    s.kind = SessionKind::Telnet;
                }
                s.auth = match field("authType") {
                    "" | "password" => AuthMethod::Password,
                    "keyboard-interactive" => AuthMethod::KeyboardInteractive,
                    "privateKey" => {
                        ensure!(!field("privateKeyPath").is_empty(), "第 {n} 项缺少密钥路径");
                        s.private_key_path = field("privateKeyPath").into();
                        AuthMethod::Key
                    }
                    _ => bail!("第 {n} 项认证方式暂不支持，未导入此批次"),
                };
                s.password = Secret::new(if field("authType") == "privateKey" {
                    field("passphrase")
                } else {
                    field("password")
                });
            }
            "serial" => {
                s.kind = SessionKind::Serial;
                s.serial_port = field("devicePath").into();
                s.baud_rate = p["baudRate"].as_u64().unwrap_or(0).try_into()?;
                s.data_bits = p["dataBits"].as_u64().unwrap_or(0).try_into()?;
                s.stop_bits = p["stopBits"].as_u64().unwrap_or(0).try_into()?;
                ensure!(
                    s.baud_rate > 0
                        && (5..=8).contains(&s.data_bits)
                        && (1..=2).contains(&s.stop_bits)
                        && matches!(field("parity"), "odd" | "even" | "none")
                        && matches!(field("flowControl"), "none" | "software" | "hardware"),
                    "第 {n} 项串口参数不支持"
                );
                s.parity = field("parity").into();
                s.flow_control = field("flowControl").into();
            }
            _ => bail!("第 {n} 项协议暂不支持，整批未写入。请单独导出 SSH、Telnet 或串口连接。"),
        }
        out.push(s);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn broadcast_isolates() {
        let on = HashSet::from(["a".to_string(), "b".into(), "c".into()]);
        let off = HashSet::from(["c".to_string()]);
        assert!(deliver("a", "b", &on, &off));
        assert!(deliver("c", "c", &on, &off));
        for (a, b) in [("c", "b"), ("b", "c"), ("a", "d"), ("d", "b")] {
            assert!(!deliver(a, b, &on, &off));
        }
    }
    #[test]
    fn import_is_atomic() {
        let mut v = serde_json::json!({"schemaVersion":2,"containsSecrets":true,"profiles":[{"type":"ssh","host":"localhost","name":"test","port":22,"username":"demo"}]});
        let p = profiles(&v).unwrap();
        assert_eq!(p[0].user, "demo");
        assert!(!p[0].mcp_access);
        v["profiles"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!({"type":"ftp"}));
        assert!(profiles(&v).is_err());
    }
}
