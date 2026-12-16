#!/usr/bin/env python3
"""K-507. GitHub yayın korumasını oku. --uygula yalnız eksik korumaları kurar."""
import argparse
import json
import os
import re
import subprocess
import sys

DEPO = "merbay-erp/zee"
DEPO_ID = "1425133154"
UYGULAMA = "zee-yayin-koruma"
KURULUM = "193558021"
SAHIP = "merbay-erp"
SAHIP_ID = 222360662
ORTAM = "zee-kararli"
ORTAM_YOLU = f"/environments/{ORTAM}"
POLITIKA_YOLU = ORTAM_YOLU + "/deployment-branch-policies"
KAPSAM = {"protected_branches": False, "custom_branch_policies": True}
ETIKET = {"type": "tag", "name": "v*"}
# GitHub.com'da RepositoryRole 5 depo yöneticisidir. Sadece oluşturabilir.
# https://github.com/integrations/terraform-provider-github/blob/main/docs/resources/repository_ruleset.md
YONETICI = {"actor_type": "RepositoryRole", "actor_id": 5, "bypass_mode": "always"}
KURALLAR = {
    "zee-surum-etiket-kilidi": (["update", "deletion"], []),
    "zee-surum-etiket-olusturma": (["creation"], [YONETICI]),
}


class Engel(Exception):
    pass


class OnkosulEngeli(Engel):
    """GitHub koşullu PUT için HTTP 412 döndürdü."""


def iste(kosul, neden):
    if not kosul:
        raise Engel(neden)


def api(yol, yontem="GET", veri=None, *, koruma_token=None):
    cevre = None
    if koruma_token is not None:
        # Uygulama yalnız kural ayrıntısı ve değişmez yayın ayarını okur. İş belirteci
        # ile yerel gh kimlikleri bu alt sürece aktarılmaz.
        iste(koruma_token and yontem == "GET" and veri is None and re.fullmatch(r"/(?:rulesets/[1-9][0-9]*|immutable-releases)", yol),
             "uygulama yalnız koruma ayarlarını okuyabilir")
        cevre = {"GH_TOKEN": koruma_token, "GH_PROMPT_DISABLED": "1", "PATH": os.environ["PATH"],
                 "HOME": os.environ["HOME"]}
    komut = ["gh", "api", "--hostname", "github.com", "--method", yontem,
             "-H", "Accept: application/vnd.github+json", "-H", "X-GitHub-Api-Version: 2026-03-10",
             f"/repos/{DEPO}{yol}"]
    if yontem == "PUT":
        # Ortam PUT işlemi mevcut ayarları da değiştirebilir. Yalnız yeni ortam isteriz.
        komut += ["-H", "If-None-Match: *"]
    if veri is not None:
        komut += ["--input", "-"]
    try:
        sonuc = subprocess.run(komut, input=json.dumps(veri).encode() if veri is not None else b"",
                               capture_output=True, timeout=30, check=False, env=cevre)
    except (OSError, subprocess.TimeoutExpired) as hata:
        raise Engel(f"gh api {yontem} {yol} çalıştırılamadı") from hata
    if sonuc.returncode:
        kod = re.search(rb"HTTP ([0-9]{3})\b", sonuc.stderr)
        bilgi = " HTTP " + kod[1].decode() if kod else ""
        tur = OnkosulEngeli if kod and kod[1] == b"412" else Engel
        raise tur(f"gh api {yontem} {yol} başarısız{bilgi}")
    return json.loads(sonuc.stdout)


def koruma_okuyucusu(cevre):
    # Belirteci git, imza araçları ve diğer gh çağrılarından önce ortamdan çıkar.
    token = cevre.pop("ZEE_KORUMA_TOKEN", "")
    if not cevre.get("GITHUB_ACTIONS"):
        iste(not token, "uygulama erişimi yalnız Actions içinde kullanılabilir")
        return api
    iste(cevre["GITHUB_ACTIONS"] == "true" and cevre.get("GITHUB_REPOSITORY") == DEPO
         and cevre.get("GITHUB_REPOSITORY_ID") == DEPO_ID
         and cevre.get("ZEE_KORUMA_UYGULAMA") == UYGULAMA
         and cevre.get("ZEE_KORUMA_KURULUM") == KURULUM, "koruma uygulaması, kurulum veya depo farklı")
    iste(token.strip() and cevre.get("GH_TOKEN") and token != cevre["GH_TOKEN"],
         "ayrı koruma uygulaması erişimi gerekli")

    def oku(yol):
        if yol.startswith("/rulesets/") or yol == "/immutable-releases":
            return api(yol, koruma_token=token)
        return api(yol)

    return oku


def degismezlik(istek):
    # Bu denetim ayarı açamaz. Kapalı ayar hem 404 hem enabled=false dönebilir.
    kayit = istek("/immutable-releases")
    iste(type(kayit) is dict and kayit.get("enabled") is True,
         "değişmez GitHub yayınları etkin değil")


def liste(istek, yol, alan=None):
    kayitlar = []
    for sayfa in range(1, 101):
        yanit = istek(f"{yol}?per_page=100&page={sayfa}")
        kisim = yanit[alan] if alan else yanit
        iste(isinstance(kisim, list) and len(kisim) <= 100, f"{yol} liste biçimi")
        kayitlar.extend(kisim)
        if len(kisim) < 100:
            if alan:
                iste(type(yanit["total_count"]) is int and yanit["total_count"] == len(kayitlar),
                     f"{yol} eksik liste")
            return kayitlar
    raise Engel(f"{yol} liste sınırı")


def adi_bul(kayitlar, ad):
    es = [k for k in kayitlar if k["name"].casefold() == ad.casefold()]
    if not es:
        return None
    iste(len(es) == 1 and es[0]["name"] == ad, f"{ad} ad çakışması")
    kimlik = es[0]["id"]
    iste(type(kimlik) is int and kimlik > 0, f"{ad} kayıt kimliği")
    return kimlik


def sahip_mi(kisi):
    return (kisi["login"] == SAHIP and type(kisi["id"]) is int and kisi["id"] == SAHIP_ID
            and kisi["type"] == "User")


def ortam(istek, uygula):
    kimlik = adi_bul(liste(istek, "/environments", "environments"), ORTAM)
    if kimlik is None:
        iste(uygula, "ortam eksik")
        try:
            yeni = istek(ORTAM_YOLU, "PUT", {
                "reviewers": [{"type": "User", "id": SAHIP_ID}],
                "prevent_self_review": False, "can_admins_bypass": False,
                "deployment_branch_policy": KAPSAM,
            })
            kimlik = adi_bul([yeni], ORTAM)
        except OnkosulEngeli:
            # Koşullu PUT sonrasında ortam görünebilir. PUT'u yineleme.
            kimlik = adi_bul(liste(istek, "/environments", "environments"), ORTAM)
            if kimlik is None:
                raise
    kayit = istek(ORTAM_YOLU)
    iste(kimlik is not None and adi_bul([kayit], ORTAM) == kimlik, "ortam kimliği değişti")
    # GitHub REST bu alanı her erişim düzeyinde sunmayabilir. Yokluk kanıt değildir.
    iste("can_admins_bypass" in kayit, "can_admins_bypass okunamadı")
    iste(kayit["can_admins_bypass"] is False, "yönetici atlaması kapalı olmalı")
    kurallar = kayit["protection_rules"]
    onay = [k for k in kurallar if k["type"] == "required_reviewers"]
    iste(len(onay) == 1 and len(onay[0]["reviewers"]) == 1, "tek zorunlu onaylayan gerekli")
    kisi = onay[0]["reviewers"][0]
    iste(kisi["type"] == "User" and sahip_mi(kisi["reviewer"]), "proje sahibi kimliği")
    kapsam = kayit["deployment_branch_policy"]
    iste(kapsam and kapsam["protected_branches"] is False and kapsam["custom_branch_policies"] is True,
         "özel etiket kapsamı gerekli")
    politikalar = liste(istek, POLITIKA_YOLU, "branch_policies")
    if not politikalar and uygula:
        istek(POLITIKA_YOLU, "POST", ETIKET)
        politikalar = liste(istek, POLITIKA_YOLU, "branch_policies")
    iste(len(politikalar) == 1 and all(politikalar[0].get(k) == v for k, v in ETIKET.items()),
         "yalnız v* etiketlerine izin verilmeli")


def etiket(istek, uygula, ad):
    turler, istisnalar = KURALLAR[ad]
    kapsam = {"ref_name": {"include": ["refs/tags/v*"], "exclude": []}}
    kimlik = adi_bul(liste(istek, "/rulesets"), ad)
    if kimlik is None:
        iste(uygula, "etiket kuralı eksik")
        yeni = istek("/rulesets", "POST", {
            "name": ad, "target": "tag", "enforcement": "active", "conditions": kapsam,
            "bypass_actors": istisnalar, "rules": [{"type": tur} for tur in turler],
        })
        kimlik = adi_bul([yeni], ad)
        iste(kimlik is not None, "yeni kural kimliği")
    kayit = istek(f"/rulesets/{kimlik}")
    iste(adi_bul([kayit], ad) == kimlik and kayit["source_type"] == "Repository"
         and kayit["source"] == DEPO and kayit["target"] == "tag", "kural kaynağı")
    iste(kayit["enforcement"] == "active" and kayit["conditions"] == kapsam, "etkin v* kapsamı")
    iste(sorted(k["type"] for k in kayit["rules"]) == sorted(turler), "kural işlemleri")
    for kural in kayit["rules"]:
        ayar = kural.get("parameters", {})
        iste(ayar == {} or (kural["type"] == "update" and set(ayar) == {"update_allows_fetch_and_merge"}
                            and ayar["update_allows_fetch_and_merge"] is False), "kural parametreleri")
    # GET /rulesets/{id} yazma yetkisi yoksa bypass_actors alanını gizleyebilir.
    iste(type(kayit.get("bypass_actors")) is list, "bypass_actors okunamadı")
    aktorler = kayit["bypass_actors"]
    iste(aktorler == istisnalar and all(type(a["actor_id"]) is int for a in aktorler),
         "kural atlama izinleri")


def denetle(istek, uygula=False):
    depo = istek("")
    iste(depo["full_name"] == DEPO and sahip_mi(depo["owner"]), "depo ve sahip kimliği")
    if uygula:
        iste(not os.getenv("GITHUB_ACTIONS") and depo["permissions"]["admin"] is True,
             "kurulum yalnız yerel depo yöneticisine açık")
    engeller = []
    # Ortamın kurulamadığı durumda etiket korumasını bağımsız dene.
    for ad in [ORTAM, *KURALLAR]:
        try:
            if ad == ORTAM:
                ortam(istek, uygula)
            else:
                etiket(istek, uygula, ad)
        except Engel as hata:
            engeller.append(f"{ad} — {hata}")
        except (KeyError, TypeError, ValueError, AttributeError, IndexError):
            engeller.append(f"{ad} — eksik veya bozuk API yanıtı")
    if engeller:
        raise Engel(" | ".join(engeller))
    if uygula:
        denetle(istek)


def main():
    ayrac = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    ayrac.add_argument("--uygula", action="store_true", help="Mevcut ayarları ezmeden eksikleri kur")
    args = ayrac.parse_args()
    try:
        okuyucu = koruma_okuyucusu(os.environ)
        denetle(okuyucu, args.uygula)
        if os.getenv("GITHUB_ACTIONS"):
            degismezlik(okuyucu)
    except Engel as hata:
        sys.exit(f"BLOCKED — {hata}")
    except (KeyError, TypeError, ValueError, AttributeError, IndexError):
        sys.exit("BLOCKED — eksik veya bozuk depo yanıtı")
    print(f"PASS — {DEPO} · {ORTAM} · {SAHIP} ({SAHIP_ID}) · refs/tags/v*")
    if os.getenv("GITHUB_ACTIONS"):
        print(f"GB-230 · {UYGULAMA} · kurulum {KURULUM} · iki kuralda bypass_actors ve değişmez yayın ayarı doğrulandı")


if __name__ == "__main__":
    main()
