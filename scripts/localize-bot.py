#!/usr/bin/env python3
"""Set the bot's profile metadata for Telegram locales.

Requires BOT_TOKEN. BOT_API_URL defaults to https://api.telegram.org.

Edit PROFILES to customize names/descriptions for self-hosted deployments.
"""

from __future__ import annotations

import json
import os
import sys
import urllib.error
import urllib.request

API_BASE = os.environ.get("BOT_API_URL", "https://api.telegram.org").rstrip("/")
LIMITS = {"name": 64, "short_description": 120, "description": 512}
METHODS = {
    "name": "setMyName",
    "short_description": "setMyShortDescription",
    "description": "setMyDescription",
}

# None = default profile (English fallback).
PROFILES = {
    None: {
        "name": "YouTube, TikTok, Instagram Downloader | MediaDLX",
        "short_description": "Download YouTube, TikTok, Instagram & more. HD video, MP3, files over 2GB, automatic splitting. 1000+ sites.",
        "description": "📥 Download videos, music, reels and shorts directly in Telegram!\n\nYouTube • TikTok • Instagram • X (Twitter) • Reddit • Twitch • SoundCloud • 1000+ sites\n\n⚡️ Paste a link, choose quality, get your file.\n\n• HD MP4 & MP3 with cover art\n• 1080p / 720p / 480p / 360p\n• Downloads larger than 2 GB\n• Automatic splitting into 2 GB parts\n• Instant cached downloads\n• Private chats & groups\n\n🚀 Press Start to download!",
    },
    "ru": {
        "name": "Скачать видео YouTube, TikTok, Instagram",
        "short_description": "Скачивайте видео и музыку с YouTube, TikTok, Instagram и других сайтов. HD, MP3, файлы >2 ГБ.",
        "description": "📥 Скачивайте видео, музыку, Reels и Shorts прямо в Telegram!\n\nYouTube • TikTok • Instagram • X (Twitter) • Reddit • Twitch • SoundCloud • 1000+ сайтов\n\n⚡️ Вставьте ссылку, выберите качество и получите файл.\n\n• HD MP4 и MP3 с обложкой\n• 1080p / 720p / 480p / 360p\n• Файлы больше 2 ГБ\n• Автоматическое разбиение на части по 2 ГБ\n• Мгновенная выдача из кэша\n• Личные чаты и группы\n\n🚀 Нажмите Start, чтобы начать!",
    },
    "uk": {
        "name": "Завантажити відео YouTube, TikTok, Instagram",
        "short_description": "Завантажуйте відео та музику з YouTube, TikTok, Instagram та інших сайтів. HD, MP3, файли >2 ГБ.",
        "description": "📥 Завантажуйте відео, музику, Reels і Shorts прямо в Telegram!\n\nYouTube • TikTok • Instagram • X (Twitter) • Reddit • Twitch • SoundCloud • 1000+ сайтів\n\n⚡️ Вставте посилання, виберіть якість і отримайте файл.\n\n• HD MP4 і MP3 з обкладинкою\n• 1080p / 720p / 480p / 360p\n• Файли більше 2 ГБ\n• Автоматичне розбиття на частини по 2 ГБ\n• Миттєва видача з кешу\n• Особисті чати та групи\n\n🚀 Натисніть Start, щоб почати!",
    },
    "es": {
        "name": "Descargar videos YouTube, TikTok, Instagram",
        "short_description": "Descarga videos y música de YouTube, TikTok, Instagram y más. HD, MP3, archivos de más de 2 GB.",
        "description": "📥 ¡Descarga vídeos, música, reels y shorts directamente en Telegram!\n\nYouTube • TikTok • Instagram • X (Twitter) • Reddit • Twitch • SoundCloud • 1000+ sitios\n\n⚡️ Pega un enlace, elige la calidad y recibe tu archivo.\n\n• MP4 HD y MP3 con portada\n• 1080p / 720p / 480p / 360p\n• Descargas de más de 2 GB\n• División automática en partes de 2 GB\n• Descargas instantáneas desde caché\n• Chats privados y grupos\n\n🚀 ¡Pulsa Start para descargar!",
    },
    "pt": {
        "name": "Baixar vídeos YouTube, TikTok, Instagram",
        "short_description": "Baixe vídeos e músicas do YouTube, TikTok, Instagram e mais. HD, MP3, arquivos acima de 2 GB.",
        "description": "📥 Baixe vídeos, músicas, reels e shorts diretamente no Telegram!\n\nYouTube • TikTok • Instagram • X (Twitter) • Reddit • Twitch • SoundCloud • 1000+ sites\n\n⚡️ Cole um link, escolha a qualidade e receba seu arquivo.\n\n• MP4 HD e MP3 com capa\n• 1080p / 720p / 480p / 360p\n• Downloads maiores que 2 GB\n• Divisão automática em partes de 2 GB\n• Downloads instantâneos do cache\n• Chats privados e grupos\n\n🚀 Pressione Start para baixar!",
    },
    "id": {
        "name": "Download Video YouTube, TikTok, Instagram",
        "short_description": "Unduh video & musik dari YouTube, TikTok, Instagram, dan lainnya. HD, MP3, file di atas 2 GB.",
        "description": "📥 Unduh video, musik, reels, dan shorts langsung di Telegram!\n\nYouTube • TikTok • Instagram • X (Twitter) • Reddit • Twitch • SoundCloud • 1000+ situs\n\n⚡️ Tempel tautan, pilih kualitas, dan dapatkan file Anda.\n\n• MP4 HD & MP3 dengan sampul\n• 1080p / 720p / 480p / 360p\n• Unduhan lebih dari 2 GB\n• Pemecahan otomatis menjadi bagian 2 GB\n• Unduhan instan dari cache\n• Chat pribadi & grup\n\n🚀 Tekan Start untuk mengunduh!",
    },
    "hi": {
        "name": "YouTube, TikTok, Instagram वीडियो डाउनलोडर",
        "short_description": "YouTube, TikTok, Instagram और अन्य साइटों से वीडियो व संगीत डाउनलोड करें। HD, MP3, 2GB से बड़ी फ़ाइलें।",
        "description": "📥 Telegram में सीधे वीडियो, संगीत, Reels और Shorts डाउनलोड करें!\n\nYouTube • TikTok • Instagram • X (Twitter) • Reddit • Twitch • SoundCloud • 1000+ साइटें\n\n⚡️ लिंक पेस्ट करें, क्वालिटी चुनें और फ़ाइल पाएं।\n\n• HD MP4 और कवर के साथ MP3\n• 1080p / 720p / 480p / 360p\n• 2 GB से बड़ी फ़ाइलें\n• 2 GB भागों में स्वचालित विभाजन\n• कैश से तुरंत डाउनलोड\n• निजी चैट और समूह\n\n🚀 डाउनलोड करने के लिए Start दबाएँ!",
    },
    "ar": {
        "name": "تحميل فيديوهات يوتيوب وتيك توك وإنستغرام",
        "short_description": "حمّل الفيديوهات والموسيقى من يوتيوب وتيك توك وإنستغرام وغيرها. HD، MP3، ملفات أكبر من 2 جيجابايت.",
        "description": "📥 حمّل الفيديوهات والموسيقى والريلز والقصص القصيرة مباشرةً في تيليجرام!\n\nYouTube • TikTok • Instagram • X (Twitter) • Reddit • Twitch • SoundCloud • أكثر من 1000 موقع\n\n⚡️ الصق الرابط، اختر الجودة، واحصل على ملفك.\n\n• MP4 بدقة HD وMP3 مع غلاف\n• 1080p / 720p / 480p / 360p\n• تنزيل ملفات أكبر من 2 جيجابايت\n• تقسيم تلقائي إلى أجزاء بحجم 2 جيجابايت\n• تنزيل فوري من الذاكرة المؤقتة\n• محادثات خاصة ومجموعات\n\n🚀 اضغط Start للتنزيل!",
    },
    "tr": {
        "name": "YouTube, TikTok, Instagram Video İndir",
        "short_description": "YouTube, TikTok, Instagram ve daha fazlasından video ve müzik indir. HD, MP3, 2 GB'den büyük dosyalar.",
        "description": "📥 Videoları, müzikleri, reels ve shorts içeriklerini doğrudan Telegram'da indirin!\n\nYouTube • TikTok • Instagram • X (Twitter) • Reddit • Twitch • SoundCloud • 1000+ site\n\n⚡️ Bağlantıyı yapıştırın, kaliteyi seçin ve dosyanızı alın.\n\n• HD MP4 ve kapaklı MP3\n• 1080p / 720p / 480p / 360p\n• 2 GB'tan büyük indirmeler\n• 2 GB'lık parçalara otomatik bölme\n• Önbellekten anında indirme\n• Özel sohbetler ve gruplar\n\n🚀 İndirmek için Start'a basın!",
    },
    "fa": {
        "name": "دانلود ویدیو یوتیوب، تیک تاک و اینستاگرام",
        "short_description": "ویدیو و موسیقی را از یوتیوب، تیک تاک، اینستاگرام و بیشتر دانلود کنید. HD، MP3، فایل‌های بیش از ۲ گیگابایت.",
        "description": "📥 ویدیوها، موسیقی‌ها، ریلز و شورت‌ها را مستقیم در تلگرام دانلود کنید!\n\nYouTube • TikTok • Instagram • X (Twitter) • Reddit • Twitch • SoundCloud • بیش از ۱۰۰۰ سایت\n\n⚡️ لینک را بچسبانید، کیفیت را انتخاب کنید و فایل را دریافت کنید.\n\n• MP4 با کیفیت HD و MP3 با کاور\n• 1080p / 720p / 480p / 360p\n• دانلود فایل‌های بیش از ۲ گیگابایت\n• تقسیم خودکار به بخش‌های ۲ گیگابایتی\n• دانلود فوری از کش\n• چت‌های خصوصی و گروه‌ها\n\n🚀 برای دانلود Start را بزنید!",
    },
}


def validate_profiles() -> None:
    for lang, profile in PROFILES.items():
        label = lang or "default"
        for field, limit in LIMITS.items():
            text = profile[field]
            length = len(text)
            if length > limit:
                raise ValueError(f"{label}.{field}: {length} chars exceeds Telegram limit {limit}")


def api_call(token: str, method: str, payload: dict) -> None:
    url = f"{API_BASE}/bot{token}/{method}"
    body = json.dumps(payload).encode("utf-8")
    request = urllib.request.Request(url, data=body, headers={"Content-Type": "application/json"})
    try:
        with urllib.request.urlopen(request, timeout=20) as response:
            result = json.loads(response.read().decode("utf-8"))
    except urllib.error.HTTPError as exc:
        detail = exc.read().decode("utf-8", errors="replace")
        raise RuntimeError(detail.replace(token, "<token>")) from None
    except urllib.error.URLError as exc:
        raise RuntimeError(str(exc).replace(token, "<token>")) from None
    if not result.get("ok"):
        raise RuntimeError(str(result.get("description", result)).replace(token, "<token>"))


def main() -> int:
    token = os.environ.get("BOT_TOKEN", "").strip()
    if not token:
        print("BOT_TOKEN is required", file=sys.stderr)
        return 2
    try:
        validate_profiles()
    except ValueError as exc:
        print(f"invalid profile metadata: {exc}", file=sys.stderr)
        return 2

    dry_run = "--dry-run" in sys.argv[1:]
    failures = 0
    for lang, profile in PROFILES.items():
        label = lang or "default"
        for field, method in METHODS.items():
            payload = {field: profile[field]}
            if lang:
                payload["language_code"] = lang
            if dry_run:
                print(f"{label}: {method} ({len(profile[field])} chars)")
                continue
            try:
                api_call(token, method, payload)
                print(f"{label}: {method} ok")
            except RuntimeError as exc:
                failures += 1
                print(f"{label}: {method} failed: {exc}", file=sys.stderr)
    return 1 if failures else 0


if __name__ == "__main__":
    raise SystemExit(main())
