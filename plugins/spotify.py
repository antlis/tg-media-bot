#!/usr/bin/env python3
"""Resolve Spotify track links to a YouTube result via yt-dlp search.

Spotify streaming is DRM-only; this mirrors the track metadata search approach
used by spotDL without adding a Spotify/YouTube API dependency.
"""

import html
import json
import os
import re
import shutil
import subprocess
import sys
import urllib.parse
import urllib.request

TRACK_RE = re.compile(r"^https?://open\.spotify\.com/(?:intl-[a-z-]+/)?track/([A-Za-z0-9]+)", re.I)
UA = "Mozilla/5.0 (X11; Linux x86_64; rv:158.0) Gecko/20100101 Firefox/158.0"


def track_title(url: str, track_id: str) -> str:
    embed = f"https://open.spotify.com/embed/track/{track_id}"
    try:
        req = urllib.request.Request(embed, headers={"User-Agent": UA})
        with urllib.request.urlopen(req, timeout=15) as resp:
            page = resp.read().decode("utf-8", "replace")
        m = re.search(r"<title[^>]*>(.*?)</title>", page, re.S | re.I)
        if m:
            title = html.unescape(m.group(1)).strip()
            title = re.sub(r"\s*\|\s*Spotify\s*$", "", title, flags=re.I)
            if title:
                return title[:300]
    except Exception:
        pass
    try:
        oembed = "https://open.spotify.com/oembed?url=" + urllib.parse.quote(url, safe="")
        req = urllib.request.Request(oembed, headers={"User-Agent": UA})
        with urllib.request.urlopen(req, timeout=15) as resp:
            data = json.loads(resp.read().decode("utf-8", "replace"))
        return str(data.get("title") or "").strip()[:300]
    except Exception:
        return ""


def youtube_search(query: str) -> str:
    if not query:
        return ""
    ytdlp = os.environ.get("YTDLP_PATH") or shutil.which("yt-dlp") or "yt-dlp"
    cmd = [
        ytdlp, "--ignore-config", "--no-warnings", "--flat-playlist",
        "--playlist-items", "1", "--print", "%(webpage_url)s", f"ytsearch1:{query}",
    ]
    try:
        out = subprocess.run(cmd, capture_output=True, text=True, timeout=60, check=False).stdout
    except Exception:
        return ""
    for line in out.splitlines():
        line = line.strip()
        if line.startswith(("http://", "https://")):
            return line
    return ""


def main() -> int:
    url = sys.argv[1] if len(sys.argv) > 1 else ""
    m = TRACK_RE.match(url)
    if not m:
        return 1
    title = track_title(url, m.group(1))
    video = youtube_search(title)
    if not video:
        return 1
    print(json.dumps({"url": video, "referer": "https://www.youtube.com/", "cookies": True}))
    return 0


if __name__ == "__main__":
    sys.exit(main())
