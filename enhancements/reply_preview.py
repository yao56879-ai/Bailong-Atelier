"""Extract a plain-text bubble without changing the original reply or its history."""

import re

LIMIT = 72
_LABEL = re.compile(
    r"^(?:一句话(?:总结|结论)?|结论|结果|摘要|重点|总结|TL;DR|Summary|Bottom line)\s*(?:[:：]\s*|$)",
    re.I,
)
_ACTION = re.compile(
    r"(?<!不)需要(?:主人|你|您)(?:先|再)?(?:确认|授权|选择|登录|提供)|请(?:主人|你|您)?(?:先)?(?:确认|授权|登录)|尚未(?:完成|执行|提交|保存|发送|部署|通过)|仍未(?:完成|通过)|暂时无法|未能(?:完成|提交|启动)|无法继续"
)
_END = re.compile(r"[。！？!?]+[”’」』）)♡♥]*|\.(?=\s|$)")
_LIST = re.compile(r"^(?:>\s*|[-*+]\s+|\d+[)）、]\s*|\d+\.\s+)")


def _brief(line):
    stops = [m.end() for m in _END.finditer(line) if m.end() <= LIMIT]
    if len(line) <= LIMIT and len(stops) <= 2:
        return line
    if stops and (stops[0] >= 10 or len(stops) > 1):
        return line[: stops[:2][-1]]
    part = line[: LIMIT - 1]
    split = max(part.rfind(c) for c in "，、；,; ")
    return (part[:split] if split >= LIMIT // 2 else part).rstrip() + "…"


def reply_preview(text):
    """Prefer a labeled conclusion or the lead paragraph, including a needed action."""
    raw = str(text or "").partition("<oai-mem-citation>")[0].strip()
    lines = []
    marked = None
    code = None
    want_next = False
    for n, raw_line in enumerate(raw.splitlines()):
        line = raw_line.strip()
        if code:
            if line.startswith(code):
                code = None
            continue
        if line.startswith(("~~~", "```")):
            code = line[:3]
            continue
        if not line or line.startswith("|") or re.fullmatch(r"[-=*_ ]{3,}", line):
            continue
        line = re.sub(r"!\[[^]]*\]\([^)]*\)", "", line)
        line = re.sub(r"\[([^]]+)\]\([^)]*\)", r"\1", line)
        line = re.sub(r"https?://\S+", "", line)
        listed = _LIST.match(line)
        heading = re.match(r"^#{1,6}\s+", line)
        if heading or listed:
            line = line[(heading or listed).end() :]
        line = line.replace("`", "").replace("**", "").strip()
        if not line:
            continue
        if _LABEL.match(line):
            line = _LABEL.sub("", line)
            want_next = True
            if not line:
                continue
        elif heading:
            continue
        if want_next and marked is None:
            marked = line
        want_next = False
        lines.append((n, line, bool(listed)))
    if not lines:
        return "点「详情」查看完整内容。"
    if len(raw) <= LIMIT and len(lines) <= 2 and not marked and "\n\n" not in raw:
        return "\n".join(line for _, line, _ in lines)
    i, lead, listed = lines[0]
    if len(lines) > 1:
        j, second, bullet = lines[1]
        if lead.endswith(("如下：", "如下:")) or re.fullmatch(
            r"(?:好的?|没问题|可以)(?:，没问题)?[！!。～~]*", lead
        ):
            lead = second
        elif (
            j == i + 1
            and not listed
            and not bullet
            and second != lead
            and len(lead) + len(second) < LIMIT
        ):
            lead += " " + second
    answer = _brief(marked or lead)
    # A necessary next step or blocker can matter more than a preceding success.
    for _, line, _ in lines:
        match = _ACTION.search(line)
        if match and match.group() not in answer:
            start = max((m.end() for m in _END.finditer(line, 0, match.start())), default=0)
            notice = _brief(line[start:].strip())
            together = answer + " " + notice
            return together if len(together) <= LIMIT else notice
    return answer
