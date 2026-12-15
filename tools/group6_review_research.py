"""Manual Java → Rust review: core/research, including integration limitations."""

REVIEWED = {}


def add(cls, names, status, evidence):
    for name in names.split():
        key = (cls, name)
        if key in REVIEWED:
            raise ValueError(f"duplicate review: {key}")
        REVIEWED[key] = (status, evidence)


G = "minecolonies-research/src/global.rs"
L = "minecolonies-research/src/local.rs"
N = "research_nbt.rs"

# GlobalResearch.java: fields and each modifier checked against parse_researches,
# calc_tree and ColonyResearch; Java mutable factories / components are separate.
add("GlobalResearch", "getId getParent getBranch getDepth getSortOrder isInstant isHidden isAutostart isImmutable hasOnlyChild getCostList getResearchRequirements getChildren getEffects",
    "частично", f"{G}::GlobalResearchTree::parse_researches/calc_tree → поля Research; прямой доступ вместо Java API")
add("GlobalResearch", "getName getSubtitle", "частично",
    f"{G}::GlobalResearchTree::parse_researches → строки Research; TranslatableContents не создаётся")
add("GlobalResearch", "addChild", "частично",
    f"{G}::GlobalResearchTree::calc_tree; построение при reload, нет публичной мутации")
add("GlobalResearch", "addCost addEffect addRequirement", "частично",
    f"{G}::GlobalResearchTree::parse_researches; заполнение при reload, нет публичной мутации")
add("GlobalResearch", "canDisplay canResearch", "частично",
    f"{L}::ColonyResearch::can_research; отдельный UI canDisplay не подключён")
add("GlobalResearch", "hasEnoughResources", "частично",
    "research_payment.rs::plan; не учитывает инвентарь университета")
add("GlobalResearch", "hasResearchedChild", "перенесено", f"{L}::ColonyResearch::has_researched_child")
add("GlobalResearch", "startResearch", "перенесено", f"{L}::ColonyResearch::start_free")

add("GlobalResearchBranch", "getName getSubtitle getType getSortOrder getHidden", "частично",
    f"{G}::Branch::from_json → поля Branch; публичный доступ вместо Java методов")
add("GlobalResearchBranch", "getBaseTime", "частично",
    f"{G}::Branch::base_time; Rust u32 вместо Java signed int")
add("GlobalResearchBranch", "getHoursTime", "частично",
    f"{G}::Branch::hours; использует u32 base_time")
add("GlobalResearchBranch", "writeToNBT", "TODO(Port) группа 6",
    f"{G}::Branch::from_json; NBT глобального дерева и отправка не подключены")

add("GlobalResearchEffect", "getEffect getId getName getSubtitle", "частично",
    f"{G}::GlobalResearchTree::parse_researches → ResearchEffect; текстовые аргументы Java не строятся")
add("GlobalResearchEffect", "getRegistryEntry", "не нужно",
    f"{G}::ResearchEffect; конкретный Rust-тип заменяет Forge registry entry")
add("GlobalResearchEffect", "overrides", "перенесено", f"{G}::ResearchEffect::overrides")
add("GlobalResearchEffect", "writeToNBT", "TODO(Port) группа 6",
    f"{G}::ResearchEffect; сериализация глобальных эффектов для сети отсутствует")

add("GlobalResearchFactory", "getFactoryInputType getFactoryOutputType", "не нужно",
    f"{G}::Research; статические Rust-типы вместо Java TypeToken")
add("GlobalResearchFactory", "getNewInstance", "частично",
    f"{G}::GlobalResearchTree::parse_researches; создаётся из JSON, не через фабрику")
add("GlobalResearchFactory", "getSerializationId serialize deserialize", "TODO(Port) группа 6",
    f"{G}::Research; Java NBT/packet GlobalResearchFactory не подключена")

add("GlobalResearchTree", "addBranchData addResearch reset", "частично",
    f"{G}::GlobalResearchTree::from_json/calc_tree; полный reload snapshot вместо инкрементальной регистрации")
add("GlobalResearchTree", "getAutostartResearches", "частично",
    f"{G}::GlobalResearchTree::from_json → autostart; хранятся ID")
add("GlobalResearchTree", "getBranchData", "частично",
    f"{G}::GlobalResearchTree::branch/base_time; отсутствующая ветка по branch() возвращает None")
add("GlobalResearchTree", "getBranches", "частично",
    f"{G}::GlobalResearchTree::sorted_branches; порядок сортируется, Java возвращает ключи")
add("GlobalResearchTree", "getEffectsForResearch", "частично",
    f"{G}::GlobalResearchTree::find → Research.effects; отдельного Java метода нет")
add("GlobalResearchTree", "getPrimaryResearch", "перенесено", f"{G}::GlobalResearchTree::primary_research")
add("GlobalResearchTree", "getResearch", "частично",
    f"{G}::GlobalResearchTree::research/find; неизвестная ветка безопасно возвращает None")
add("GlobalResearchTree", "getResearchForEffect", "частично",
    f"{G}::effect_index; строится по запросу, а не поддерживается при регистрации")
add("GlobalResearchTree", "hasResearch", "частично",
    f"{G}::GlobalResearchTree::has_research/research; два Java overload представлены отдельно")
add("GlobalResearchTree", "hasResearchEffect", "перенесено", f"{G}::GlobalResearchTree::has_effect")
add("GlobalResearchTree", "isResearchRequirementsFulfilled", "частично",
    f"{L}::ColonyResearch::requirement_met/try_start; проверка только поддержанных типов")
add("GlobalResearchTree", "getResearchResetCosts", "TODO(Port) группа 6",
    "research_messages.rs::start; сброс и его конфиг-стоимость не подключены")
add("GlobalResearchTree", "handleGlobalResearchTreeMessage sendGlobalResearchTreePackets serializeNetworkData",
    "TODO(Port) группа 6", "research_data.rs::Loader::prepare; глобальный сетевой снимок не реализован")

add("GlobalResearchTreeMessage", "fromBytes getExecutionSide onExecute toBytes",
    "TODO(Port) группа 6", "research_view.rs::register; синхронизируется локальное дерево, не глобальное")

add("LocalResearch", "getBranch getDepth getId getProgress getState setProgress setState",
    "частично", f"{L}::LocalResearch → публичные поля; Rust u32 вместо Java int")
add("LocalResearch", "research", "частично",
    f"{L}::ColonyResearch::research; событие завершения для квестов не передаётся")

add("LocalResearchFactory", "getFactoryInputType getFactoryOutputType", "не нужно",
    f"{L}::LocalResearch; статические Rust-типы вместо Java TypeToken")
add("LocalResearchFactory", "getNewInstance", "частично",
    f"{L}::ColonyResearch::start_free; Rust создаёт запись непосредственно")
add("LocalResearchFactory", "getSerializationId", "перенесено", f"{N}::write_record → NType 29")
add("LocalResearchFactory", "serialize deserialize", "частично",
    f"{N}::write_record/read_record; NBT реализован, packet overload не реализован")

add("LocalResearchTree", "addResearch", "частично",
    f"{L}::ColonyResearch::add; Java-событие квеста при завершении не отправляется")
add("LocalResearchTree", "attemptBeginResearch", "частично",
    "research_messages.rs::start/register; оплата университета, звуки и creative config отсутствуют")
add("LocalResearchTree", "attemptResetResearch", "TODO(Port) группа 6",
    f"{L}::ColonyResearch::reset; игровой reset с оплатой не подключён")
add("LocalResearchTree", "branchFinishedHighestLevel", "перенесено", f"{L}::ColonyResearch::branch_finished_highest_level")
add("LocalResearchTree", "finishResearch", "частично",
    f"{L}::ColonyResearch::finish; событие QuestObjectiveEventHandler отсутствует")
add("LocalResearchTree", "getCompletedList", "частично",
    f"{L}::ColonyResearch::completed; возвращает итератор ID, не Java copy")
add("LocalResearchTree", "getResearch", "перенесено", f"{L}::ColonyResearch::get")
add("LocalResearchTree", "getResearchInProgress", "частично",
    f"{L}::ColonyResearch::in_progress; стабильный порядок вместо HashMap")
add("LocalResearchTree", "hasCompletedResearch", "перенесено", f"{L}::ColonyResearch::has_completed")
add("LocalResearchTree", "isComplete", "перенесено", f"{L}::ColonyResearch::is_complete")
add("LocalResearchTree", "readFromNBT", "частично",
    f"{N}::load_tree; миграция старых namespace и квестовые уведомления отсутствуют")
add("LocalResearchTree", "writeToNBT", "частично",
    f"{N}::save_tree; неизвестные записи не удаляются без миграции")
add("LocalResearchTree", "removeResearch", "частично",
    f"{L}::ColonyResearch::reset/remove; как игровой путь не подключён")
add("LocalResearchTree", "resetEffects", "частично",
    f"{L}::ColonyResearch::recompute_effects; игровой reset не подключён")

add("ResearchEffectCategory", "get", "перенесено", f"{G}::EffectCategory::get")
add("ResearchEffectCategory", "getDisplay", "перенесено", f"{G}::EffectCategory::display")
add("ResearchEffectCategory", "getMaxLevel", "перенесено", f"{G}::EffectCategory::max_level")
add("ResearchEffectCategory", "getId getName getSubtitle", "частично",
    f"{G}::parse_effect_categories → поля EffectCategory; вместо Java getters")
add("ResearchEffectManager", "applyEffect", "перенесено", f"{L}::EffectManager::apply")
add("ResearchEffectManager", "getEffectStrength", "перенесено", f"{L}::EffectManager::strength")
add("ResearchEffectManager", "removeAllEffects", "перенесено", f"{L}::EffectManager::clear")
