# winrust-terminal — дизайн форка Warp

Терминал на базе открытого клиента [warpdotdev/warp](https://github.com/warpdotdev/warp) для WinRust: без аккаунта, без облака, вся «крутость» — локально. Репозиторий: форк [limeflash/winrust-terminal](https://github.com/limeflash/winrust-terminal), ветка `winrust-terminal` (по умолчанию) поверх `master`, который повторяет upstream. Установщик WinRust скачивает готовый терминал из релизов форка (фаза 10).

Решения владельца (2026-12-05):
- **AI:** сначала вырезаем облачный AI полностью; локальные CLI-агенты (Vibe, Claude Code, Codex, OpenCode) остаются; к AI на своих моделях вернёмся позже.
- **Интеграция:** плагин WinRust — ставится инсталлятором WinRust, открывается хоткеем и из Win+X-меню.
- **Имя:** `winrust-terminal` (WinRust Terminal).

Лицензия: клиент — AGPLv3 (`warpui`/`warpui_core` — MIT). Для личного пользования ограничений нет; при публикации сборок (релизы winrust-re публичны) — ветка форка в публичном репо с исходниками закрывает требование offer-source.

---

## Статус (фаза 0 — база)

Готово и проверено:
- [x] Форк upstream на GitHub, toolchain 1.94.0.
- [x] Сборочные зависимости Windows: MSVC 14.44 + Win SDK 26100 (уже стояли), jq, protoc, CMake, LLVM/libclang (winget).
- [x] Патч `app_target_dir` (`crates/warp_util/src/path.rs:340`): уважает `CARGO_TARGET_DIR`, когда он задан — иначе сборку на диск с местом не положить (их TODO CORE-2805). Сборка идёт в `D:\warp-target`.
- [x] Базовая сборка **как есть**: `cargo build -p warp` — успешно; `D:\warp-target\debug\warp-oss.exe` (debug, ~404 МБ). conpty.dll/dxcompiler/icon кладутся билдом рядом с exe.
- [ ] Запуск вживую и осмотр (сделать руками: `D:\warp-target\debug\warp-oss.exe`).

Сборка (git-bash, повторяемая):
```bash
export CARGO_TARGET_DIR="D:/warp-target" LIBCLANG_PATH="C:\Program Files\LLVM\bin" \
  PATH="/c/Program Files/CMake/bin:<protoc-bin>:<jq-dir>:/c/Program Files/LLVM/bin:$PATH"
cargo build -p warp
```
Отладочная сборка с нуля ≈ 1,5–2 ч, инкремент ≈ 5 мин. TUI (`crates/warp_tui`) не собираем: листовой крейт, заточен под облачных агентов, GUI от него не зависит.

---

## Ключевые находки

1. **OSS-канал уже «тихий»**: `app/src/bin/oss.rs` инлайнит `ChannelConfig` c `telemetry_config: None`, `autoupdate_config: None`, `crash_reporting_config: None`. Отправки телеметрии/Sentry в такой сборке нет (двойной гейт: конфиг + `is_release_bundle`). Но `server_config` остаётся `WarpServerConfig::production()` → `https://app.warp.dev` — это и есть главная работа.
2. **Логин ≠ сервер**: `is_logged_in()` — просто `credentials.is_some()` (`crates/warp_server_auth/src/auth_state.rs:341`). Локальная идентичность = новый вариант `Credentials::Local` + форк `AuthState::initialize` (`auth_state.rs:139`).
3. **ServerId — не облако**: идентичность объектов workflows/notebooks/env vars проходит через `cloud_objects::ids` (234 файла в app). Крейты `cloud_object_models/persistence` — локальные модели и SQLite; их не трогаем. Режем только синк и серверный клиент.
4. **Встроенный AI — весь облачный**: Agent Mode, passive-suggestions (интеллектуальные подсказки) → `{server}/ai/*`. Без сервера не работает в принципе → UI скрываем.
5. **Локальные CLI-агенты уже есть**: `CLIAgent` (`app/src/terminal/cli_agent.rs:162`) знает **Vibe**, Claude, Codex, OpenCode и др.; сессии видны панелью через OSC 777 (`cli_agent_sessions/listener`). У Vibe обработчика-слушателя пока нет (`listener/mod.rs:79`) — добавить по образцу Claude.
6. **MCP file-based**: терминал читает `~/.warp-oss/.mcp.json`, `~/.claude.json`, codex config, `~/.agents/.mcp.json` (`app/src/ai/mcp/mod.rs:515`) — MCP-серверы подключаются конфиг-файлами, вшивать ничего не нужно.
7. **Дефолтный терминал Windows в Warp не реализован** (`app/src/default_terminal/` — только macOS). Назначение через реестр (`DelegationConsole`/`DelegatedConsole`) делаем на стороне WinRust.
8. **cmake/protoc остаются в сборке** по причинам вне облака: aws-lc-rs (rustls → HTTPS), candle-onnx (локальный классификатор команд), `warp_multi_agent_api` (формат AI-разговоров в локальном SQLite).
9. **Обновления**: автoupdate в OSS уже мёртв (нет фичи/конфига). Для «своих» обновлений есть готовая точка `WARP_CHANNEL_VERSIONS_PATH` (`autoupdate/channel_versions.rs:16`) — потом возьмём релизы winrust-re.
10. **Выход из аккаунта стирает данные**: `log_out()` (`app/src/auth/mod.rs:273`) чистит sqlite. В форке logout запрещён.

---

## План фаз (после каждой — `cargo build -p warp` зелёный)

| # | Фаза | Суть | Объём |
|---|------|------|-------|
| 1 | Каналы | Свой бинарь по образцу `oss.rs` с локальным `ChannelConfig` (без `app.warp.dev`/`oz.warp.dev`); удалить `crates/warp_channel_config` (требует приватный генератор warp), бинари `dev/local/preview/stable` в app и warp_tui, `script/install_channel_config` | малый |
| 2 | Наблюдение | Удалить `app/src/crash_reporting/` (все call-site'ы уже `#[cfg(feature)]`), sentry-фичи/депы по workspace; телеметрию оставить выключенной конфигом, `send_telemetry_*` → no-op при желании снести модуль `server/telemetry/` | малый |
| 3 | Идентичность | `Credentials::Local` + локальный `User` в `initialize`; `is_local_identity()` + ранние return в poller'ах (`server/cloud_objects/update_manager.rs:688`, `workspaces/update_manager.rs:168,285`), `AIRequestUsageModel`, privacy-sync, ~15 мягких гейтов; скрыть UI логина (`root_view.rs:1929`), logout из меню, `UserAccountDisabled`-ветку | средний |
| 4 | Серверный AI, биллинг | Стаб `AIClient` (`server_api/ai.rs:1594`); удалить биллинг/pricing/usage/credits, `chatgpt_subscription`, `cloud_environments`/`cloud_runners`/`prewarmed_sandbox`, passive-suggestions; скрыть «New agent» (обе ветки облачные) и upgrade-баннеры; `local_agent_task_sync_model` (синк локальных конверсаций на сервер) — вырезать; CLI-агенты остаются | большой |
| 5 | Синк Drive → local-only | `NoopObjectClient` (`server_api/object.rs`); удалить `server/sync_queue.rs`, `update_manager.rs`, `listener.rs`, `settings/cloud_preferences_syncer*`; из `drive/` вырезать sharing/инвайты/trash-облако; workflows/notebooks/env vars остаются в локальном SQLite | большой |
| 6 | Auth-хирургия | Удалить UI логина (`auth_view*`, `login_*`, `web_handoff`, `paste_auth_token_modal`), `warp_server_client`, `firebase`, oauth2-деп; session sharing (`terminal/shared_session/`, `session-sharing-protocol`, фичи viewing/creating_shared_sessions); `remote_server/auth_context.rs` → стаб None | большой |
| 7 | GraphQL | Обрезать `crates/graphql`: удалить `client.rs`, `subscriptions/`, серверные операции; типы/scalars остаются (или полная срезка с заменой `ServerTimestamp` и конверсий) | средний |
| 8 | Брендинг | Бинарь `winrust-terminal` (`[[bin]]` + `default-run`), `AppId::new("dev","winrust","WinRustTerminal")`, scheme `winrust-terminal://`, `WINDOW_TITLE`, меню, About, `WARP_APP_NAME`/ProductName в `build.rs:474,512`, иконки `app/channels/winrust/*`, `windows-installer.iss` | средний |
| 9 | Стиль WinRust и агенты | Тема Obsidian (токены из `design\obsidian`, Inter + JetBrains Mono), свои дефолты; OSC-слушатель Vibe; панель подтверждений агента, «Send to agent» у блока, экран Agents (мокапы `G:\projects\winrust-wt\design\winrust-terminal\`) | средний |
| 10 | Плагин WinRust | Релизы форка: zip (exe + conpty/OpenConsole/dxcompiler) + `manifest.txt`/`manifest.sig` тем же ключом, что у winrust-re (`winrust-sign`). В winrust: галочка «Terminal» в установщике скачивает последний релиз форка, проверяет подпись и sha256, ставит в Program Files; install/uninstall/rollback (образец — winrust-disk); автообновление WinRust смотрит и в релизы форка; хоткей Ctrl+Alt+T и пункт Win+X «Терминал» → winrust-terminal; «открыть здесь» в реестре (deep links уже есть: `winrust-terminal://action/new_tab?path=…`); дефолтный терминал Windows — ключи `DelegationConsole`/`DelegatedConsole` | средний |

Порядок фаз 3–7 допускает перестановку; но «стабы раньше удаления» (крейт удаляется, только когда все его потребители уже стаблены) — обязательное правило.

### Anonymous local identity (фаза 3, ядро)

1. `crates/warp_server_auth/src/credentials.rs`: вариант `Credentials::Local` — `bearer_token() → AuthToken::NoAuth`, `login_token() → None`, `is_externally_managed() → true` (никакого refresh/reauth).
2. `auth_state.rs:139` `initialize`: всегда локальный `User` — `local_id` из `anonymous_id` (уже персистится, `anonymous_id.rs:21`), `is_onboarded = true`, `anonymous_user_type = None` (важно: тогда `is_anonymous_or_logged_out() == false` и все UI-гейты открываются).
3. `PersistAction` для `Local` → `DoNothing`.
4. `AuthSession::get_or_refresh_access_token` (`session.rs:241`): `Local → Ok(AuthToken::NoAuth)`.
5. Гасим всё, что «включается» от залогиненности: pollers, credits, privacy-sync, referral, usage history, harness availability — один `is_local_identity()` и ранние return.
6. UI: экран логина не показывается (`is_logged_in()==true`), logout из меню убрать, `Settings → Account` — статичная строка «Local identity».
7. `WarpServerConfig::production()` в форке-конфиге → фиктивный `http://127.0.0.1:9` (URL должен быть валидным для парсинга), Firebase-ключ не нужен: `Credentials::Local` никогда не попадает в `fetch_auth_tokens`.

### Что режем, что оставляем (сводка)

| Модуль | Стратегия |
|---|---|
| `firebase`, `warp_server_client`, `warp_channel_config` | удалить |
| `crates/graphql` | типы оставить, клиент/подписки удалить (финальная фаза) |
| `cloud_object_client` | оставить + `NoopObjectClient` |
| `cloud_object_models/persistence`, `cloud_objects` (ServerId), `app/src/cloud_object`, `drive` (без sharing) | оставить — локальные модели/UI |
| `managed_secrets(+_wasm)`, GCP/AWS-драйверы, `iap_identity_minter` | удалить (серверные креды) |
| `remote_server` (SSH на свои машины) | оставить (не облако), auth-контекст → None |
| `billing/`, `pricing/`, credits/usage, `chatgpt_subscription`, passive-suggestions, Agent Mode (встроенный AI) | удалить/скрыть |
| автoupdate | отключен конфигом (модуль мёртв); свои обновления — фаза 10 |
| телеметрия, Sentry | конфиг `None` (уже), модули удалить |
| workflows, notebooks, env vars, темы, launch configs, блоки (SQLite), автодополнение (fig-сигнатуры), MCP file-based, палитра, хоткеи, сплиты | **остаются** |
| `crates/ai` | оставить (локальная инфраструктура: api_keys, skills, index); срезать graphql-конверсии и geap/aws-креды |

---

## Риски

1. **AI-фичи молча ломаются** — любой «обманутый» `is_logged_in` включает походы на сервер → 401 → баннеры «login expired». Обязанность фаз 3–4: погасить pollers ДО открытия гейтов. Признак успеха: в логе нет запросов к `*.warp.dev`.
2. **`log_out()` стирает sqlite** — logout недоступен; `AuthFailed(UserAccountDisabled)`-ветка (`root_view.rs:3651`) вырезается.
3. **Смена AppId переносит данные** — для новой установки не проблема; но не забыть, что старый `WarpOss`-профиль не подхватится.
4. **Серверные feature-флаги**: эксперименты не приходят; набор `FeatureFlag` фиксируем на compile-time, иначе UI-ветки (напр. `AccountFirstOnboarding`) ведут себя неожиданно.
5. **Синк-очередь**: пока жив `SyncQueue`, «залипшие» pending-объекты. Фаза 5 целиком про это.
6. **Обновления upstream**: ветка — patch-series поверх master; при мердже учитывать, что файлы, которых у нас больше нет, upstream трогает — конфликты решать в пользу вырезания.

## Открытые вопросы (к следующей сессии)

- База данных/настройки: свои директории (`%APPDATA%\WinRust\terminal`) с первого релиза — или переиспользовать `~/.warp-oss`? (рекомендую свои, переезд потом дороже).
- Warpify (ssh/subshell с блоками) — локальная функция; незакоммиченная обрезка настроек убрала её страницу по ошибке, вернуть.
- OSC-слушатель Vibe: реализуем сами или ждём плагин?
- Дефолтный терминал Windows: делать ли в WinRust сразу (реестр) или после ручной обкатки.
