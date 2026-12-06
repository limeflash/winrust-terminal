<h1 align="center">WinRust Terminal</h1>

<p align="center">
  <img alt="Windows 10 и 11, x64" src="https://img.shields.io/badge/Windows-10%20%7C%2011%20x64-14b8a6?style=flat-square&logo=windows&logoColor=white&labelColor=0f172a">
  <img alt="Написан на Rust" src="https://img.shields.io/badge/Rust-1.94-14b8a6?style=flat-square&logo=rust&logoColor=white&labelColor=0f172a">
  <img alt="Лицензия: AGPL-3.0" src="https://img.shields.io/badge/license-AGPL--3.0-14b8a6?style=flat-square&labelColor=0f172a">
  <a href="https://github.com/warpdotdev/warp"><img alt="Форк warpdotdev/warp" src="https://img.shields.io/badge/fork%20of-warpdotdev%2Fwarp-14b8a6?style=flat-square&logo=github&logoColor=white&labelColor=0f172a"></a>
</p>

<p align="center">
  <sub><a href="README.md">English</a> · Русский</sub>
</p>

<h2 align="center">Терминал Warp — без аккаунта и облака.</h2>

<p align="center">
  Терминал <a href="https://github.com/limeflash/winrust-re">WinRust RE</a> на основе открытого клиента <a href="https://github.com/warpdotdev/warp">Warp</a>. Всё, за что Warp любят, остаётся: блоки, нормальный редактор ввода, автодополнение, палитра команд, workflows, сплиты. Всё, что требует серверов Warp, уходит: ни входа, ни телеметрии, ни кредитов, ни тарифов. Работает на твоей машине и ни с кем не разговаривает.
</p>

<p align="center">
  <img src="docs/design/01-main.png" width="960" alt="Дизайн главного окна: слева запущенные агенты, библиотека и дерево проекта; блоки команд с кодами выхода; подсказки над редактором ввода; сессия Claude Code в соседней панели с полосой подтверждения правки">
</p>

<p align="center"><sub>Картинки на этой странице — дизайн-макеты в стиле WinRust, ещё не скриншоты.</sub></p>

> [!WARNING]
> В работе. Первый релиз (v0.1.0) — открытый клиент Warp, где аккаунт заменён локальной идентичностью, а все адреса warp.dev отключены; облачные части вырезаются, стиль WinRust — следом. Подробно: [план](WINRUST-TERMINAL.md).

## Что остаётся от Warp

- **Блоки.** Команда и её вывод — один блок: код выхода, время, копирование, повтор, поиск внутри, выделение.
- **Редактор ввода.** Многострочное редактирование как в редакторе кода, подсветка, автодополнение для сотен команд по спецификациям Warp, подсказки из истории серым текстом, поиск по Ctrl+R.
- **Палитра команд** — для всего, что умеет окно, и для файлов, workflows и истории.
- **Вкладки и сплиты**, раскладки запуска (несколько панелей со своими командами разом), возврат закрытой панели.
- **Workflows, notebooks и переменные окружения** — в локальной базе вместо Warp Drive.
- **Warpify** для ssh и subshell: блоки и подсказки и на удалённой стороне.
- **Темы**, свои сочетания клавиш, Vim-режим в редакторе.
- **Локальные CLI-агенты.** Claude Code, Codex, Mistral Vibe и OpenCode работают в своих панелях; терминал показывает их состояние через их хуки и уведомления OSC 777.
- **MCP-серверы** из обычных конфигов (`.claude.json`, конфиг Codex, `.agents/.mcp.json`).
- **Просмотр и ревью кода**: открыть файл из вывода, посмотреть и откатить дифф агента.

## Что убрано

| Убрано | Почему |
|---|---|
| Аккаунт, вход и выход, команды, рефералы | Входить некуда; вместо аккаунта — локальная идентичность, и «выход» никогда ничего не стирает |
| Встроенный AI Warp: Agent Mode, облачные агенты, кредиты, биллинг, тарифы | Работает только на серверах Warp. Свои агенты в терминале остаются |
| Синхронизация Warp Drive, шаринг, общие сессии | Workflows и notebooks остаются — локально |
| Телеметрия, отчёты о падениях, автообновление Warp | Терминал обновляет WinRust из релизов этого репозитория |

## Что добавляет WinRust

<table>
<tr>
<td width="50%"><img src="docs/design/02-palette.png" alt="Дизайн палитры команд: workflows, действия, история и файлы в одном списке; параметры выбранного workflow заполняются в превью"></td>
<td width="50%"><img src="docs/design/03-agents.png" alt="Дизайн экрана агентов: состояние каждого локального агента, его шаги и сделанные изменения с откатом и коммитом"></td>
</tr>
<tr>
<td><b>Одна палитра</b> для действий, workflows, файлов, истории и агентов. Параметры workflow заполняются прямо в превью.</td>
<td><b>Все агенты в одном месте</b>: кто ждёт тебя, кто работает, что изменил. Подтвердить правку, не выискивая запрос в выводе.</td>
</tr>
<tr>
<td><img src="docs/design/04-settings.png" alt="Дизайн настроек: никаких страниц аккаунта; найденные на ПК агенты с хуками и плашка «ничего не уходит с этого ПК»"></td>
<td valign="middle">

- Вид WinRust: те же цвета, шрифты и элементы, что у всего рабочего стола, светлая и тёмная тема.
- **Send to agent** у упавшего блока: команда и вывод уходят в запрос твоему агенту.
- **Полоса подтверждения** под панелью агента.
- Уведомления в баре WinRust, когда агент ждёт или закончил.
- Открывается по Ctrl+Alt+T и через «Открыть в терминале» в проводнике.

</td>
</tr>
</table>

## Установка

Через [WinRust RE](https://github.com/limeflash/winrust-re/releases/latest): отметь **Terminal** в установщике. Он скачает последний релиз этого репозитория (`WinRustTerminal-x64.zip`, 148 МБ), проверит по SHA-256 из релиза и распакует в `Program Files\winrust-terminal`. Ежедневное обновление WinRust ставит новые релизы, не закрывая открытые окна терминала. Без интернета установщик ставит старый встроенный терминал WinRust, а следующее обновление заменяет его.

Или вручную: распакуй zip из [Releases](https://github.com/limeflash/winrust-terminal/releases/latest) куда угодно и запусти `warp-oss.exe`.

## Сборка

Нужны Windows 10/11 x64, тулчейн Rust из `rust-toolchain.toml`, MSVC с Windows SDK, CMake, protoc и LLVM (libclang).

```powershell
winget install Kitware.CMake Google.Protobuf LLVM.LLVM jqlang.jq
$env:LIBCLANG_PATH = 'C:\Program Files\LLVM\bin'
$env:CARGO_TARGET_DIR = 'D:\warp-target'   # по желанию: диск с местом, отладочная сборка большая
cargo build -p warp --bin warp-oss
```

Первая отладочная сборка — час-два, дальше несколько минут.

## Ветки

- `winrust-terminal` — этот терминал, ветка по умолчанию.
- `master` — повторяет [warpdotdev/warp](https://github.com/warpdotdev/warp) без изменений; исправления оттуда вливаются в нашу ветку.

## Лицензия

AGPL-3.0, как у клиента Warp ([LICENSE-AGPL](LICENSE-AGPL)); `crates/warpui` и `crates/warpui_core` — MIT ([LICENSE-MIT](LICENSE-MIT)). Исходники каждой сборки — в этом репозитории.

Сделано на основе работы команды [Warp](https://www.warp.dev). WinRust Terminal не создан, не одобрен и не поддерживается Warp; Warp — их товарный знак.
