# حلّ کنندهٔ معادله (calculatorcli)

[English README](README.en.md) · [آخرین نسخه و فایل‌های آماده](https://github.com/amirHosseinM-7/calculatorcli/releases/latest)

یک ماشین‌حساب و حلّ کنندهٔ معادلهٔ دسکتاپی استاندارد برای **ویندوز، مک و لینوکس** که هم رابط گرافیکی بومی دارد و هم حالت خط فرمان. رابط پیشفرض فارسی است و با `--en` به انگلیسی تغییر میکند.

## قابلیتها

- حل دقیق معادلات خطی، درجهٔ دوم، سوم و چهارم (با ریشههای کاملاً سادهشده و تقریب اعشاری)
- حل معادلات درجهٔ بالاتر از طریق تجزیهٔ دقیق و در صورت نیاز روش عددی
- معادلات رادیکالی و گویا، و دستگاه معادلات خطی
- نمایش مراحل حل، نمودار، تاریخچه و کپی کردن نتیجه به کلیپبورد
- فونتهای فارسی و ریاضی **داخل فایل اجرایی قرار دارند**؛ نیازی به نصب فونت نیست
- پشتیبانی کامل از رسم فارسی (RTL) و شکلدهی پیشرفتهٔ حروف
- خروجی تمیز در ترمینال: رنگها فقط وقتی هست که ترمینال واقعی وجود داشتهباشد و `NO_COLOR` تنظیم نشدهباشد

---

## دانلود نسخهٔ آماده

از [صفحهٔ آخرین انتشار](https://github.com/amirHosseinM-7/calculatorcli/releases/latest) فایل مربوط به سیستم عامل خود را بگیرید:

| سیستم عامل | فایل | توضیح |
| --- | --- | --- |
| **Windows 10/11 (x64)** | `calculatorcli-v…-windows-x86_64.zip` | شامل `calculatorcli.exe` |
| **macOS Apple Silicon (M1/M2/M3/M4/M5)** | `calculatorcli-v…-macos-aarch64.tar.gz` | مکهای ARM |
| **macOS Intel** | `calculatorcli-v…-macos-x86_64.tar.gz` | مکهای Intel یا اجرا با Rosetta 2 |
| **Linux x86_64** | `calculatorcli-v…-linux-x86_64.tar.gz` |رایجترین توزیعها |
| **Linux aarch64** | `calculatorcli-v…-linux-aarch64.tar.gz` | ARM64 مانند Raspberry Pi 4 |

فایل `checksums.txt` در همان صفحه قرار دارد و برای بررسی صحت دانلود قابل استفاده است.

---

## راهنمای ویندوز (توضیحات کاملتر)

نسخهٔ ویندوز یک فایل اجرایی مستقل است؛ **نیازی به نصب Rust، پایتون یا کتابخانهٔ اضافی ندارد**.

### 1. دانلود و استخراج

1. فایل `calculatorcli-v…-windows-x86_64.zip` را از صفحهٔ انتشار دانلود کنید.
2. روی فایل راستکلیک کرده و **Extract All…** را بزنید (یا در PowerShell:
   `Expand-Archive .\calculatorcli-v0.1.0-windows-x86_64.zip -DestinationPath .\calculatorcli`).
3. وارد پوشهای که استخراج شد بشوید؛ فایل `calculatorcli.exe` در آنجاست.
4. برای اجرای رابط گرافیکی، روی `calculatorcli.exe` دوبار کلیک کنید. پنجرهای ترمینال همراهش باز نمیشود.

### 2. اجرا از PowerShell یا CMD

در پوشهای که `calculatorcli.exe` قرار دارد، PowerShell را باز کنید و بنویسید:

```powershell
.\calculatorcli.exe              # رابط گرافیکی فارسی
.\calculatorcli.exe --en         # رابط گرافیکی انگلیسی
.\calculatorcli.exe --cli        # ماشینحساب در ترمینال
.\calculatorcli.exe --cli --en   # ترمینال به انگلیسی
.\calculatorcli.exe --version
```

⚠️ در PowerShell حتماً از `.\` قبل از نام فایل استفاده کنید. بدون آن PowerShell فایل را به عنوان یک دستورInternal جستجو میکند و پیام «`'calculatorcli.exe' is not recognized`» میدهد. همچنین میتوانید از مسیر کامل مانند `C:\Users\You\Desktop\calculatorcli\calculatorcli.exe` استفاده کنید.

### 3. مشکلات رایج ویندوز

| پیام / رفتار | دلیل و راه حل |
| --- | --- |
| **Windows protected your PC** (SmartScreen) | چون فایل امضای دیجیتال ندارد. روی **More info** سپس **Run anyway** کلیک کنید. میتوانید صحت فایل را با `Get-FileHash calculatorcli.exe -Algorithm SHA256` و مقایسه با `checksums.txt` بررسی کنید. |
| آنتیویروس فایل را قرنطینه کرد | فایلهای Rust امضانشده گاهی False positive میگیرند. پس از بررسی checksum، از مسیر **Virus & threat protection → Protection history** گزینهٔ **Allow on device** را بزنید. |
| حروف فارسی به شکل نامفهوم نمایش داده میشود | از **Windows Terminal** استفاده کنید یا در CMD دستور `chcp 65001` را اجرا کنید. برنامه خودش کدپیج ترمینال خروجی را UTF-8 میکند، ولی تنظیمات فونت ترمینال هم مهم است. |
| **`The input line is too long`** یا پنجرهٔ سیاه سریع بسته میشود | فایل ZIP را کاملاً استخراج کنید و از داخل پوشهٔ استخراجشده اجرا کنید؛ اجرای مستقیم از داخل ZIP یا از مسیر خیلی طولانی ممکن است کار نکند. |
| **Execution policy** | اجرای `.exe` با Policy-poweredShell مشکلی ندارد؛ محدودیت ExecutionPolicy فقط برای فایلهای `.ps1` است. اگر اسکریپتی نوشتید، از `Set-ExecutionPolicy -Scope Process -ExecutionPolicy Bypass` استفاده کنید. |
| کتابخانهٔ DLL کم است | تمام محتویات ZIP را استخراج کنید. نسخهٔ x64 فقط روی ویندوز 64 بیتی کار میکند. |

برای حذف برنامه کافی است پوشهٔ استخراجشده را پاک کنید؛ هیچ رجیستری یا سرویسهای نصب نمیشود.

---

## مک (macOS)

```bash
tar -xzf calculatorcli-v…-macos-aarch64.tar.gz
cd calculatorcli-v…-macos-aarch64
xattr -d com.apple.quarantine calculatorcli   # در صورت نمایش هشدار Gatekeeper
./calculatorcli                               # رابط گرافیکی فارسی
./calculatorcli --cli                         # حالت ترمینال
```

مکهای Intel از بستهٔ `macos-x86_64` استفاده میکنند. روی مک ARM میشود بستهٔ Intel را هم با Rosetta 2 اجرا کرد، ولی بستهٔ `aarch64` سریعتر است.

## لینوکس

```bash
tar -xzf calculatorcli-v…-linux-x86_64.tar.gz
cd calculatorcli-v…-linux-x86_64
chmod +x calculatorcli
./calculatorcli --en          # رابط گرافیکی
./calculatorcli --cli --fa    # ترمینال فارسی
```

برای نمایش رابط گرافیکی باید یک نشست گرافیکی (X11 یا Wayland) وجود داشتهباشد. حالت `--cli` روی سرورهای بدون رابط گرافیکی هم کار میکند. نصب بستههایی مانند `libxkbcommon`، `libwayland` و `libx11` در سیستمهای مینیمال ممکن است لازم باشد.

---

## اجرا از روی سورس (همهٔ سیستم عاملها)

نیاز: Rust پایدار ( editions 2024 و بالاتر ). نصب از [rustup.rs](https://rustup.rs):

```bash
git clone https://github.com/amirHosseinM-7/calculatorcli.git
cd calculatorcli
cargo test --locked
cargo run --release             # رابط گرافیکی فارسی
cargo run --release -- --en     # انگلیسی
cargo run --release -- --cli    # ترمینال
```

روی ویندوز دستورات بالا را در PowerShell یا Git Bash اجرا کنید.

### بیلد کراسپلتفرم

برای ساخت بستهٔ سیستم عامل دیگری روی ماشین خود:

```bash
rustup target add x86_64-pc-windows-gnu      # ویندوز (نیاز به mingw-w64)
cargo build --release --locked --target x86_64-pc-windows-gnu

rustup target add x86_64-unknown-linux-gnu   # لینوکس (نیاز به cross linker)
cargo build --release --locked --target x86_64-unknown-linux-gnu
```

اسکریپت `.github/workflows/release.yml` تمام بیلدها را بهصورت خودکار روی GitHub Actions و بهصورت بومی برای هر سیستم عامل انجام میدهد.

---

## نحوهٔ استفاده

 گزینهها:

| گزینه | اثر |
| --- | --- |
| (بدون گزینه) | رابط گرافیکی فارسی |
| `--en` / `--english` | رابط گرافیکی انگلیسی |
| `--fa` / `--persian` | فارسی (پیشفرض) |
| `--lang=fa` یا `--lang=en` | انتخاب صریح زبان |
| `--cli` | ماشینحساب ترمینال |
| `--version`, `-V` | نمایش نسخه |
| `--help`, `-h` | راهنما |

نمونه ورودیها:

```text
2 + 3 * 4
2x + 3 = 11
x^2 - 5x + 6 = 0
x^3 - 6x^2 + 11x - 6 = 0
x^4 - 5x^2 + 4 = 0
sqrt(x + 3) = x - 3
(2x + 1)/(x - 3) = 4
x + y = 5; x - y = 1
```

نحو: `^` یا `**` برای توان، ضرب ضمنی (`2x`، `3(x+1)`)، علامتهای یونیکد `√` و `²` و اعداد اعشاری که به کسر دقیق تبدیل میشوند.

---

## ساختار پروژه

```text
src/
  main.rs        انتخاب زبان، گزینهها و تنظیمات مختص ویندوز
  cli.rs         ماشینحساب ترمینال و رنگبندی ایمن
  gui.rs         رابط Iced، RTL، فونتهای داخلی و نمودارها
  solver/        پارس، تجزیهٔ چندجملهایها، رادیکالها و حل عددی
  i18n.rs        متنهای فارسی و انگلیسی
  mathfmt.rs     تبدیل متن ریاضی به نمایش تایپوگرافیک
  plot.rs        رسم نمودار معادلات
assets/fonts/    فونتهای Vazirmatn، JetBrains Mono و STIX Two Math
tests/           تستهای یکپارچه
```

## انتشار

هر بار که یک تگ `v…` pushed شود، GitHub Actions روی پنج هدف (ویندوز x64، مک ARM/Intel، لینوکس x64/ARM64) بیلد میگیرد، تستها را اجرا میکند و فایلها را همراه با `checksums.txt` به همان تگ ضمیمه میکند.

---

توضیح: هیچ اطلاعات شخصی جمعآوری نمیشود و برنامه کاملاً آفلاین کار میکند.
