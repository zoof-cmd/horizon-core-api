# Сверка Domum Ornamentum и Structurize — не завершена

Ниже указаны только записи, по которым проверены перечисленные детали; это не
полная сверка реестров. Остальные записи, состояния, предметы блоков и динамические
свойства требуют проверки.

| ID | Статус и причина |
| --- | --- |
| `domum_ornamentum:blockpaperwall` | Частично: `PaperWallBlock` наследует `AbstractBlockPane`, а не стену; выбран шаблон стеклянной панели. Текстуры и свойства от материала требуют дальнейшей проверки. |
| `domum_ornamentum:blocktiledpaperwall` | Частично: тот же класс `PaperWallBlock`; выбран шаблон панели. Остальное требует дальнейшей проверки. |
| `structurize:blocksubstitution` | Частично: куб `[0.125, 0.875]` для outline/collision; условное прохождение с scan tool и отдельная форма опоры не перенесены. |
| `structurize:blocktagsubstitution` | Частично: наследует `BlockSubstitution`, те же ограничения; данные block entity и clone item требуют отдельной реализации. |
| `structurize:blockfluidsubstitution` | Частично: наследует обычный `Block`, а не `BlockSubstitution`; остаётся полнокубическая форма шаблона. |
| `structurize:blocksolidsubstitution` | Частично: наследует обычный `Block`, а не `BlockSubstitution`; остаётся полнокубическая форма шаблона. |

У материально-текстурируемых блоков DO материал хранится в
`MateriallyTexturedBlockEntity`, а не определяется одним идентификатором шаблона.
Например, `PaperWallBlock.setPlacedBy` переносит `textureData` из предмета в block
entity; сам шаблон панели не воспроизводит эту динамическую текстуру. Сверка
рендеринга и хранения материала для остальных классов ещё не проведена.
