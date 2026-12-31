//! Selection and confirmation policy, independent of Slint and the sessions.
use std::collections::HashSet;

// All-mode opts new arrivals in, while explicit selections stay fixed. An
// empty explicit selection must never start including newly connected tabs.
#[derive(Default)]
pub(super) struct Recipients {
    only_listed: bool,
    exceptions: HashSet<String>,
}

impl Recipients {
    pub fn blocked(&self, id: &str) -> bool {
        self.only_listed != self.exceptions.contains(id)
    }

    pub fn toggle(&mut self, id: &str) -> bool {
        if !self.exceptions.remove(id) {
            self.exceptions.insert(id.to_owned());
        }
        self.blocked(id)
    }

    pub fn only(&mut self, ids: impl IntoIterator<Item = String>) {
        self.only_listed = true;
        self.exceptions = ids.into_iter().collect();
    }

    pub fn blocked_in(&self, online: &HashSet<String>) -> HashSet<String> {
        online
            .iter()
            .filter(|id| self.blocked(id))
            .cloned()
            .collect()
    }
}

// Advisory only. Match common destructive commands at a command boundary,
// not a literal printed by echo/printf. Do not retain any shell input.
pub(super) fn looks_risky(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.split([';', '|', '&']).any(|segment| {
        // A redirect or a variable in an argument should not mask the
        // command, e.g. "root# rm -r $HOME/cache > cleanup.log".
        let segment = segment.trim_start();
        let after_prompt = segment
            .split_once(['$', '#', '>', '❯', '➜', '➤', '»'])
            .map(|(_, tail)| tail);
        risky_command(segment) || after_prompt.is_some_and(risky_command)
    })
}

fn risky_command(segment: &str) -> bool {
    let mut words = segment.split_whitespace().peekable();
    while let Some(word) = words.peek().copied() {
        if matches!(word, "-u" | "-g" | "--user" | "--group") {
            words.next();
            words.next();
        } else if matches!(word, "sudo" | "doas" | "command" | "exec" | "env")
            || word.starts_with('-')
            || word.contains('=')
        {
            words.next();
        } else {
            break;
        }
    }
    let Some(command) = words.next() else {
        return false;
    };
    let name = command.rsplit(['/', '\\']).next().unwrap_or(command);
    let name = name.strip_suffix(".exe").unwrap_or(name);
    match name {
        "rm" | "del" | "rd" | "rmdir" | "erase" | "remove-item" | "format" | "reboot"
        | "shutdown" | "poweroff" | "halt" | "restart-computer" | "stop-computer" | "mkfs"
        | "wipefs" | "drop" | "truncate" => true,
        "dd" => words.any(|s| s.starts_with("of=")),
        "git" => words.next() == Some("reset") && words.any(|s| s == "--hard"),
        "delete" => words.next() == Some("from"),
        "systemctl" => matches!(words.next(), Some("reboot" | "poweroff" | "halt")),
        _ => name.starts_with("mkfs."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn broadcast_selections_do_not_expand_silently() {
        let mut s = Recipients::default();
        assert!(!s.blocked("one"));
        assert!(s.toggle("one"));
        assert!(!s.blocked("two"));
        s.only(["one".to_string()]);
        assert!(!s.blocked("one"));
        assert!(s.blocked("two") && s.blocked("new"));
        assert!(!s.toggle("two"));
        s.only([]);
        let online = HashSet::from(["one".to_string(), "two".to_string()]);
        assert_eq!(s.blocked_in(&online), online);
    }
    #[test]
    fn broadcast_recognises_echoed_command_boundaries() {
        for s in [
            "test@host:~$ sudo /bin/rm -r example",
            "PS C:\\test> Remove-Item sample",
            "C:\\>shutdown.exe /s",
            "db> DROP TABLE example",
            "date && reboot",
            "root# git reset --hard",
            "test$ mkfs.ext4",
            "root# rm -r $HOME/cache > cleanup.log",
            "sudo -u root shutdown +5",
            "rm -f file > out",
            r"PS C:\> Remove-Item $env:temp",
        ] {
            assert!(looks_risky(s), "{s}");
        }
        for s in [
            "",
            "echo shutdown",
            "ls -l",
            "ps | grep rm",
            "rm_notes",
            "C:\\>dir",
            "git status",
        ] {
            assert!(!looks_risky(s), "{s}");
        }
    }
}
