//! Keep desktop text brief. The record always contains the original, complete reply.
const LIMIT: usize = 72;
pub fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.into();
    }
    let mut x = s.chars().take(max.saturating_sub(1)).collect::<String>();
    if let Some((i, _)) = x
        .char_indices()
        .rev()
        .find(|(_, c)| "，、；,; ".contains(*c))
        && x[..i].chars().count() >= max / 2
    {
        x.truncate(i)
    }
    format!("{}…", x.trim_end())
}
fn plain(mut line: &str) -> String {
    let mut out = String::new();
    while let Some((before, after)) = line.split_once('[') {
        let Some((label, target)) = after.split_once("](") else {
            break;
        };
        let Some((_, rest)) = target.split_once(')') else {
            break;
        };
        if let Some(b) = before.strip_suffix('!') {
            out.push_str(b)
        } else {
            out.push_str(before);
            out.push_str(label)
        }
        line = rest;
    }
    out.push_str(line);
    let mut text = out.replace("**", "").replace('`', "");
    for protocol in ["https://", "http://"] {
        while let Some(i) = text.find(protocol) {
            let n = text[i..]
                .find(|c: char| c.is_whitespace() || "。！？".contains(c))
                .unwrap_or(text.len() - i);
            text.replace_range(i..i + n, "");
        }
    }
    text.trim().to_string()
}
fn brief(s: &str) -> String {
    let mut out = String::new();
    let mut ends = Vec::new();
    for ch in s.chars().take(LIMIT) {
        out.push(ch);
        if "。！？!?".contains(ch) {
            ends.push(out.len());
        } else if "♡♥”’」』）)".contains(ch) && ends.last() == Some(&(out.len() - ch.len_utf8()))
        {
            *ends.last_mut().unwrap() = out.len();
        }
    }
    if s.len() == out.len() && ends.len() <= 2 {
        return out;
    }
    if let Some(&i) = ends
        .get(1)
        .or_else(|| ends.first().filter(|i| out[..**i].chars().count() >= 10))
    {
        return out[..i].to_owned();
    }
    truncate(s, LIMIT)
}
pub fn summary(text: &str) -> String {
    let raw = text.split("<oai-mem-citation>").next().unwrap_or("").trim();
    let mut code = None;
    let mut lines = Vec::new();
    let mut marked = None;
    let mut want = false;
    for original in raw.lines() {
        let mut line = original.trim();
        if let Some(fence) = code {
            if line.starts_with(fence) {
                code = None;
            }
            continue;
        }
        if line.starts_with("```") || line.starts_with("~~~") {
            code = Some(&line[..3]);
            continue;
        }
        if line.is_empty() || line.starts_with('|') || line.chars().all(|c| "*=-_ ".contains(c)) {
            continue;
        }
        let heading = line.starts_with('#');
        line = line.trim_start_matches(['#', '>', ' ']);
        let list = line.trim_start_matches(|c: char| c.is_ascii_digit());
        if let Some(rest) = ["- ", "* ", "+ ", "• "]
            .into_iter()
            .find_map(|p| line.strip_prefix(p))
        {
            line = rest.trim_start();
        } else if list.len() != line.len()
            && let Some(rest) = list.strip_prefix(['.', '、', ')', '）'])
        {
            line = rest.trim_start();
        }
        let mut cleaned = plain(line);
        for prefix in [
            "一句话总结",
            "一句话结论",
            "结论",
            "结果",
            "摘要",
            "重点",
            "总结",
            "TL;DR",
            "Summary",
            "Bottom line",
        ] {
            if let Some(rem) = cleaned.strip_prefix(prefix)
                && (rem.is_empty() || rem.trim_start().starts_with([':', '：']))
            {
                cleaned = rem.trim_start_matches([':', '：', ' ']).into();
                want = true;
                break;
            }
        }
        if cleaned.is_empty() || heading && !want {
            continue;
        }
        if want && marked.is_none() {
            marked = Some(cleaned.clone());
        }
        want = false;
        lines.push(cleaned);
    }
    let Some(first) = lines.first() else {
        return "点「详情」查看完整内容。".into();
    };
    if marked.is_none() && raw.chars().count() <= LIMIT && lines.len() <= 2 && !raw.contains("\n\n")
    {
        return lines.join("\n");
    }
    let lead = if lines.len() > 1
        && (matches!(
            first.trim_end_matches(['!', '！', '。', '~', '～']),
            "好" | "好的" | "没问题" | "可以"
        ) || first.ends_with("如下："))
    {
        &lines[1]
    } else {
        first
    };
    let answer = brief(marked.as_ref().unwrap_or(lead));
    for line in &lines {
        for word in [
            "请主人确认",
            "请确认",
            "请先登录",
            "请授权",
            "需要你确认",
            "需要主人授权",
            "需要你选择",
            "需要你提供",
            "尚未完成",
            "尚未执行",
            "尚未提交",
            "尚未保存",
            "尚未发送",
            "尚未部署",
            "仍未完成",
            "暂时无法",
            "未能启动",
            "无法继续",
            "未能完成",
        ] {
            if let Some((before, _)) = line.split_once(word)
                && !before.ends_with('不')
                && !answer.contains(word)
            {
                let start = before
                    .rfind(['。', '！', '？', '!', '?'])
                    .map(|i| i + before[i..].chars().next().unwrap().len_utf8())
                    .unwrap_or(0);
                let notice = brief(line[start..].trim());
                let both = format!("{answer} {notice}");
                return if both.chars().count() <= LIMIT {
                    both
                } else {
                    notice
                };
            }
        }
    }
    answer
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn long_reply() {
        let line =
            "主人，龙娘已经更新好啦！新版正在你的桌面上运行，保留了你选的劳动节装和原来的位置。♡";
        let text = format!(
            "**{line}**\n\n## 详细记录\n[查看](https://example.org)\n```\nx=3\n```\n<oai-mem-citation>"
        );
        assert_eq!(summary(&text), line);
        assert_eq!(
            summary(
                "# 步骤\n\n完成了测试。\n\n**结论**：可以使用。\n其中一项尚未保存，请确认版本。"
            ),
            "可以使用。 其中一项尚未保存，请确认版本。"
        );
        assert_eq!(summary("```\nHello\n```"), "点「详情」查看完整内容。");
        assert!(summary(&"很长的回复".repeat(300)).chars().count() <= LIMIT);
    }
}
