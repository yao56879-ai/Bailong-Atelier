"""Local holiday rules. No network or clock changes. Ordinary clothes are always remembered."""

from datetime import date, timedelta

# Name, collection, schedule as shown in the wardrobe.
OUTFITS = {
    "white": ("白色原装", "初雪", "日常"),
    "christmas": ("圣诞节", "冬青颂歌", "12 月 24 至 25 日"),
    "spring": ("春节", "梅开迎春", "除夕至正月初七"),
    "moon": ("中秋节", "桂月流光", "农历八月十五"),
    "halloween": ("万圣节", "南瓜夜游", "10 月 31 日"),
    "labor": ("劳动节", "小小工匠", "5 月 1 日"),
    "national": ("国庆节", "金星礼服", "10 月 1 至 7 日"),
}

# Gregorian MMDD pairs (regular lunar 1/1 and 8/15) for 2000 through 2099,
# generated with System.Globalization.ChineseLunisolarCalendar, skipping leap months.
# Cross-checked 2027 and 2028 against HKO calendar tables, including the October overlap.
LUNAR = """
    02050912 01241001 02120921 02010911 01220928 02090918 01291006 02180925 02070914 01261003
    02140922 02030912 01230930 02100919 01310908 02190927 02080915 01281004 02160924 02050913
    01251001 02120921 02010910 01220929 02100917 01291006 02170925 02060915 01261003 02130922
    02030912 01231001 02110919 01310908 02190927 02080916 01281004 02150924 02040913 01241002
    02120920 02010910 01220928 02100917 01301005 02170925 02060915 01261004 02140922 02020911
    01230930 02110919 02010907 02190926 02080916 01281005 02150924 02040913 01241002 02120921
    02020909 01210928 02090917 01291006 02170925 02050915 01261003 02140923 02030911 01230929
    02110919 01310908 02190926 02070916 01271005 02150924 02050912 01241001 02120920 02020910
    01220928 02090917 01291006 02170926 02060914 01261003 02140922 02030911 01240929 02100918
    01300908 02180927 02070916 01271005 02150924 02050913 01250930 02120920 02010909 01210929
""".split()


def holiday(day):
    m, d = day.month, day.day
    if m == 12 and d in (24, 25):
        return "christmas"
    if m == 10 and d == 31:
        return "halloween"
    if m == 5 and d == 1:
        return "labor"
    if 2000 <= day.year < 2000 + len(LUNAR):
        entry = LUNAR[day.year - 2000]
        festival = date(day.year, int(entry[:2]), int(entry[2:4]))
        if -1 <= (day - festival).days <= 6:
            return "spring"
        if (m, d) == (int(entry[4:6]), int(entry[6:])):
            return "moon"
    if m == 10 and d <= 7:
        return "national"
    return None


def next_change(today):
    current = holiday(today)
    for offset in range(1, 367):
        day = today + timedelta(days=offset)
        event = holiday(day)
        if event != current:
            return day, event
