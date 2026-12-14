# Пакеты Structurize в Horizon

Серверный reload-listener читает выбранные данные
`data/<namespace>/blueprints/<namespace>/<pack>/**`, включая двоичные
`.blueprint`; файлы вышестоящего datapack переопределяют нижестоящие.
`pack.json` разбирается через `structurize-packs::PackMeta`: формат 1 и все
зависимости обязательны. Готовый снимок публикуется при успешном reload;
предыдущий остаётся доступен при неуспешной подготовке. Ресурсы хранятся в
памяти, а не распаковываются в файловую систему.

Это пока не полная Java-реализация `StructurePacks`: локальные
`blueprints/*` и `blueprints/clients/*/*`, категории, выбор пакета и синхронизация
клиенту не подключены. `TODO(Library) packs.rs::ResourcePacks::load` — добавить
локальные и клиентские пакеты и приоритет Java;
`TODO(Library) packs.rs::ResourcePacks::blueprint_data` — дополнить ресурсный
источник поиском и категориями. Resource ID Horizon не принимает
имена вне допустимого синтаксиса Minecraft, поэтому такие файлы не перечисляются.
