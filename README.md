# PulseHUD

Универсальный мультимониторный дашборд в стиле **Frosted Translucent Glass (`RU | EN`)** для Windows 10/11: статистика релизов и трафика **GitHub**, аналитика публикаций **Threads**, телеметрия идей **«Вот бы!» (`votby.ru`)** и фоновая проверка донатов **ЮMoney** — в одном портативном `.exe` и в локальной сети.

> **Русский** | **[English ↓](#english)**

---

## Русский

![PulseHUD — Аналитика (RU)](assets/screenshot-main-ru.png)

### Возможности

- **Модульная сетка (`Настроить сетку` / `Зафиксировать`):**
  - Все карточки в режимах *HUD экран* и *Аналитика* свободно перетаскиваются мышкой за верхнюю панель и меняют размер за любой край или угол, а квадратный график *Динамика GitHub и Threads* и карточка **«Вот бы!»** гармонично делят экран рядом с *Проектами*.
  - Индивидуальные пропорции сохраняются в `config.json` и в браузере, есть кнопка быстрого сброса к стандартной раскладке.
- **Размещение на любом мониторе и два режима вида (`Аналитика` / `HUD экран`):**
  - В заголовке окна и в системном трее можно в один клик перенести окно на Монитор 1, 2 или 3 (`Ctrl+1..3`) и развернуть в безрамочный **Fullscreen HUD (`F11`)**.
  - Поддерживается режим «Поверх всех окон» и доступ с телефона/планшета по локальной сети (`http://IP:18420`).
- **GitHub Releases & Traffic (без 14-дневного ограничения):**
  - Публичные релизы и скачивания по каждому `.zip` / `.exe` работают даже без токена.
  - С Personal Access Token дополнительно собираются просмотры, уникальные посетители, клоны и источники переходов (включая трафик с `threads.com`), а ежедневные снимки сохраняются локально в `history.json`.
- **Threads Analytics (гибридный сбор) + Threads Autoposter:**
  - **Без Meta API**: в комплекте идёт локальное расширение для Chrome (`extension/`), которое считывает открытую в браузере сессию `threads.com` и отправляет статистику напрямую на `127.0.0.1:18420` (никаких внешних серверов).
  - **Официальный Threads Graph API**: для аккаунтов с токеном Meta for Developers.
  - **Карточка Threads Autoposter**: отображение статуса очереди публикаций, ближайших запланированных и опубликованных постов, а также статуса GitHub Actions из локальной папки или репозитория GitHub.
  - Автоматический расчёт лучших часов постинга по медиане и пометки постов `Залёт` (`> 2×` медианы) / `Ниже медианы`.
- **Донаты ЮMoney (OAuth API + страница сбора):**
  - Незаметная фоновая проверка поступлений через `yoomoney.ru/api/operation-history` с отображением суммы, комментариев и всплывающим уведомлением Windows о новом донате.
  - Опциональная проверка публичной страницы сбора `yoomoney.ru/fundraise/...`.
- **Идеи «Вот бы!» (`votby.ru`):**
  - Автоматический сбор статистики по всем опубликованным (и будущим одобренным) идеям профиля: просмотры, лайки, закладки, комментарии, общее число голосов и детальная разбивка по вариантам (`Готов платить`, `Готов использовать`, `Готов участвовать`, `Готов инвестировать`) — без токенов и накрутки просмотров.
- **Стек интерфейса без визуального шума:** React + TypeScript + Tailwind CSS + `shadcn/ui` + `Apache ECharts` + плавные переходы `transitions.dev`.
- **Стандарт Windows-утилиты:** автозапуск с Windows, защита от дублей (`Single Instance`), восстановление иконки в трее после перезапуска `explorer.exe`, переключатель `RU | EN` и встроенное обновление с GitHub Releases.

![PulseHUD — Режим HUD для второго монитора](assets/screenshot-hud-ru.png)

### Быстрый старт

1. Скачайте `pulse-hud-v1.2.8-win64.zip` со страницы **[GitHub Releases](https://github.com/88888x88888x88888-ops/pulse-hud/releases/latest)** и распакуйте в любую папку.
2. Запустите `pulse-hud.exe`.
3. Откройте **Настройки** (иконка шестерёнки):
   - **GitHub**: укажите имя пользователя/организации (при желании — PAT для Traffic API).
   - **Threads**: откройте папку `extension/` через `chrome://extensions` (Режим разработчика → *Загрузить распакованное расширение*) и вставьте токен сопряжения из вкладки *Threads*.
   - **ЮMoney**: вставьте OAuth-токен (`operation-history`) и/или ссылку `https://yoomoney.ru/fundraise/...`.
   - **Вот бы! (`votby.ru`)**: вставьте ссылку на ваш профиль `https://votby.ru/profile/...` (токены и cookie не нужны).

### Сборка из исходников

```powershell
cd ui
npm install
npm run test
npm run build
cd ..
cargo test
cargo build --release
```

### Поддержать разработку и обратная связь

Утилита бесплатна и с открытым исходным кодом. Если она оказалась полезной и экономит вам время, вы можете поддержать выход новых бесплатных утилит для Windows и Android:

- Поставьте звезду (`★ Star`) этому репозиторию — это сильно помогает другим пользователям найти утилиту.
- Донат / Поддержка автора (ЮMoney): [Поддержать разработку](https://yoomoney.ru/fundraise/1LP6PQKIMJN.261125)
- Загляните в наш общий каталог релизов: [88888x88888x88888-ops/apps-catalog](https://github.com/88888x88888x88888-ops/apps-catalog) ([Веб-витрина](https://88888x88888x88888-ops.github.io/apps-catalog/))
- Нашли баг или есть идея для новой функции? Создайте [Issue](https://github.com/88888x88888x88888-ops/pulse-hud/issues).

---

## English

![PulseHUD — Analytics (EN)](assets/screenshot-main-en.png)

**PulseHUD** is a portable Windows 10/11 desktop & multi-monitor Frosted Translucent Glass dashboard combining **GitHub Releases & Traffic**, **Threads Analytics** (Chrome Extension local sync + official Threads Graph API), **Votby.ru Ideas Telemetry** (views, likes, bookmarks, comments & 4 poll vote tiers), and **YooMoney Donations** polling into one standalone Rust + WebView2 application.

### Key Highlights

- **Free-Form Modular Grid (`Customize grid` / `Lock grid`):** drag and freely resize any module card in both Analytics and HUD View (24-column snap canvas, persisted in `config.json` & `localStorage`), with the square Activity chart, Projects Donut, and Votby.ru card balanced side-by-side.
- **Any Monitor, Windowed or Borderless Fullscreen HUD (`F11` / `Ctrl+1..3`):** move cleanly between displays from the custom titlebar or tray menu, pin on top, or view over LAN.
- **Persistent Local Snapshots:** keeps daily GitHub view counts beyond GitHub's 14-day retention limit.
- **Zero-Server Threads Chrome Extension (`extension/`) & Threads Autoposter Card:** reads your active `threads.com` session locally and pushes stats only to `127.0.0.1:18420`, plus tracks Autoposter queue, scheduled/published posts, and GitHub Actions workflow status from a local folder or GitHub repository.
- **Silent Background Auto-Refresh & YooMoney Tray Alerts:** updates silently in the background and fires a native Windows notification when a new donation arrives.
- **Modern Visualization Stack:** `shadcn/ui` + `Apache ECharts` + `transitions.dev` motion primitives + PNG snapshot export.

### Support & Feedback

- Give this repository a `★ Star` to help others discover the utility.
- Support development (YooMoney): [Donate](https://yoomoney.ru/fundraise/1LP6PQKIMJN.261125)
- Explore our catalog of other free releases: [88888x88888x88888-ops/apps-catalog](https://github.com/88888x88888x88888-ops/apps-catalog)
- Found a bug or have a feature idea? Open an [Issue](https://github.com/88888x88888x88888-ops/pulse-hud/issues).
