#!/usr/bin/env python3
"""Resolve VK single-track links to a direct audio URL via VK's web API.

Uses VK cookies from VK_COOKIES_FILE / COOKIES_FILE, or reads the Firefox
cookies database when USE_BROWSER_COOKIES=true (BROWSER_NAME=firefox).
"""

import glob
import json
import os
import re
import shutil
import sqlite3
import sys
import tempfile
import time
import urllib.parse
import urllib.request
from pathlib import Path

URL_RE = re.compile(r"^https?://(?:(?:m|new)\.)?vk\.(?:com|ru)/audio(?P<id>-?\d+_\d+(?:_[a-f0-9]+)?)", re.I)
UA = os.environ.get("VK_USER_AGENT") or (
    "Mozilla/5.0 (X11; Linux x86_64; rv:158.0) Gecko/20100101 Firefox/158.0"
)
APP_ID = "6287487"
API_VERSION = "5.282"


def _load_netscape(path: Path):
    cookies = []
    if not path.is_file():
        return cookies
    try:
        with path.open(encoding="utf-8", errors="replace") as fh:
            for line in fh:
                line = line.rstrip("\r\n")
                if line.startswith("#HttpOnly_"):
                    line = line[len("#HttpOnly_"):]
                elif not line or line.startswith("#"):
                    continue
                parts = line.split("\t")
                if len(parts) < 7:
                    continue
                domain, _include, cpath, secure, expires, name, value = parts[:7]
                try:
                    expiry = int(expires)
                except ValueError:
                    expiry = 0
                cookies.append({
                    "domain": domain.lower(),
                    "path": cpath or "/",
                    "secure": secure.upper() == "TRUE",
                    "expiry": expiry,
                    "name": name,
                    "value": value,
                })
    except OSError:
        pass
    return cookies


def _load_firefox():
    cookies = []
    roots = [Path.home() / ".mozilla/firefox", Path.home() / ".config/mozilla/firefox"]
    db_files = []
    for root in roots:
        if root.is_dir():
            db_files.extend(Path(p) for p in glob.glob(str(root / "*" / "cookies.sqlite")))
    for db in db_files:
        tmp = Path(tempfile.mkdtemp(prefix="tgmb-vk-cookies-"))
        try:
            for suffix in ("", "-wal", "-shm"):
                src = db.with_name(db.name + suffix)
                if src.exists():
                    shutil.copyfile(src, tmp / src.name)
            con = sqlite3.connect(str(tmp / db.name))
            try:
                rows = con.execute(
                    "SELECT host, path, isSecure, expiry, name, value FROM moz_cookies "
                    "WHERE lower(host) LIKE '%vk.ru' OR lower(host) LIKE '%vk.com'"
                ).fetchall()
            finally:
                con.close()
            now = time.time()
            for host, cpath, secure, expiry, name, value in rows:
                try:
                    expiry = int(expiry or 0)
                except (TypeError, ValueError):
                    expiry = 0
                if expiry and 0 < expiry < now:
                    continue
                cookies.append({
                    "domain": str(host).lower(),
                    "path": str(cpath or "/"),
                    "secure": bool(secure),
                    "expiry": expiry,
                    "name": str(name),
                    "value": str(value),
                })
            if cookies:
                return cookies
        except Exception:
            pass
        finally:
            shutil.rmtree(tmp, ignore_errors=True)
    return cookies


def _has_session(cookies) -> bool:
    return any(c["name"] in ("remixsid", "remixsid6") and c["domain"].endswith(("vk.ru", "vk.com")) for c in cookies)


def load_cookies():
    paths = []
    for var in ("VK_COOKIES_FILE", "COOKIES_FILE"):
        val = os.environ.get(var)
        if val:
            paths.append(Path(val))
    for path in paths:
        cookies = _load_netscape(path)
        if _has_session(cookies):
            return cookies
    if os.environ.get("USE_BROWSER_COOKIES", "").lower() in ("1", "true", "yes", "on"):
        browser = (os.environ.get("BROWSER_NAME") or "firefox").lower()
        if "firefox" in browser or "zen" in browser:
            cookies = _load_firefox()
            if _has_session(cookies):
                return cookies
    for path in paths:
        cookies = _load_netscape(path)
        if cookies:
            return cookies
    return []


def cookie_header(cookies, host: str) -> str:
    host = host.lower()
    out = []
    for c in cookies:
        domain = c["domain"].lower()
        if domain.startswith("."):
            ok = host == domain[1:] or host.endswith(domain)
        else:
            ok = host == domain
        if ok:
            out.append(f"{c['name']}={c['value']}")
    return "; ".join(out)


def post(url: str, form: dict, extra_headers: dict, timeout: int = 15) -> dict:
    host = urllib.parse.urlparse(url).hostname or ""
    headers = {
        "User-Agent": UA,
        "Accept": "application/json, text/javascript, */*; q=0.01",
        "Origin": "https://vk.ru",
        "Referer": "https://vk.ru/",
        "Content-Type": "application/x-www-form-urlencoded",
        "X-Requested-With": "XMLHttpRequest",
    }
    headers.update(extra_headers)
    cookies = load_cookies()
    hdr = cookie_header(cookies, host)
    if hdr:
        headers["Cookie"] = hdr
    data = urllib.parse.urlencode(form).encode()
    req = urllib.request.Request(url, data=data, headers=headers, method="POST")
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        body = resp.read().decode("utf-8", "replace")
    return json.loads(body)


def web_token() -> str:
    try:
        data = post("https://login.vk.ru/?act=web_token", {"version": "1", "app_id": APP_ID}, {})
    except Exception:
        return ""
    if data.get("type") != "okay":
        return ""
    token = (data.get("data") or {}).get("access_token")
    return token if isinstance(token, str) else ""


def audio_ref(url: str):
    m = URL_RE.match(url)
    if m:
        return m.group("id")
    parsed = urllib.parse.urlparse(url)
    if parsed.path.rstrip("/") == "/audio":
        z = urllib.parse.parse_qs(parsed.query).get("z", [""])[0]
        m = re.match(r"audio(?P<id>-?\d+_\d+(?:_[a-f0-9]+)?)", z, re.I)
        if m:
            return m.group("id")
    return ""


def main() -> int:
    url = sys.argv[1] if len(sys.argv) > 1 else ""
    ref = audio_ref(url)
    if not ref:
        return 1
    token = web_token()
    if not token:
        return 1
    query = urllib.parse.urlencode({"v": API_VERSION, "client_id": APP_ID})
    try:
        data = post(
            f"https://web.api.vk.ru/method/audio.getById?{query}",
            {"audios": ref, "v": API_VERSION, "access_token": token},
            {},
        )
    except Exception:
        return 1
    tracks = data.get("response") or []
    if not isinstance(tracks, list) or not tracks:
        return 1
    track = tracks[0]
    media = track.get("url") if isinstance(track, dict) else None
    if not isinstance(media, str) or not media.startswith(("http://", "https://")):
        return 1
    print(json.dumps({
        "url": media,
        "referer": "https://vk.ru/",
        "headers": {"User-Agent": UA},
    }))
    return 0


if __name__ == "__main__":
    sys.exit(main())
