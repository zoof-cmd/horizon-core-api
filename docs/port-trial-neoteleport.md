# NeoForge port trial: NeoTeleport

[GreencraftMC/NeoTeleport](https://github.com/GreencraftMC/NeoTeleport/tree/d80cb5f50d2d83ee06bf45556f4cc80fcc2c79d8)
has 11 Java files (seven common, two NeoForge, two Fabric), no mixins and a checked
[MIT license](https://github.com/GreencraftMC/NeoTeleport/blob/d80cb5f50d2d83ee06bf45556f4cc80fcc2c79d8/LICENSE).
The [port](../examples/ports/neoteleport) follows the NeoForge 1.21.1 entrypoint and common code.
The original license, attribution and both language files accompany the server mod.

## Direct mappings

* `NeoTeleportCommands.registerCommands` declares 14 usages. `/tpa`, `/tpahere`, `/tpaccept`
  and `/tpdeny` operate on UUIDs. `TeleportHelper` keeps the two request directions separate,
  prioritizes a normal request, limits senders to one request per five seconds, expires pending
  requests on server ticks and removes them on logout.
* `/sethome`, `/home`, `/delhome`, `/listhome` address the requesting player's records.
  `/setwarp`, `/warp`, `/delwarp` share a global registry. `source.hasPermission(2)` becomes
  `Command::op(usage, 2)` plus an execution check for warp edits and `/neoteleport reload`.
  Names retain the 32 UTF-16 unit limit and upstream forbidden characters.
* `/back` exchanges the previous and current position, including rotation and dimension.
  `living_death_post` records the death location when the player handle is still available.
* `TeleportDataManager` reads `config/neoteleport/config.json` under the instance directory.
  Defaults: `maxHomes=5`, `language="zh_cn"`, `tpaTimeoutSeconds=30`. Set `language` to
  `en_us` for English. Reload replaces the running data only after a successful read.

## Adaptations and API ownership

| Java call | Port and limitation | Owner |
|---|---|---|
| `context.getSource().getPlayerOrException()` and `Commands.argument("player", EntityArgument.player())` | The Core command tree's pure `Context` cannot carry a server host and live `PlayerRef`. Use SDK `register_commands` and `run_mod_command`, matching `CommandSource::Player` and `CommandArgumentValue::Player`. | Library |
| `Commands.argument("name", StringArgumentType.greedyString()).suggests(...)` | `<name:text>` preserves spaces. No dynamic home/warp suggestions or filtering of online names in the port. | Library |
| `TranslationManager.translate(...)` and `player.sendSystemMessage(...)` | `horizon_core_api::json` now exposes the strict parser without a Bedrock import. The server formats the two bundled catalogs and uses Core `ServerPlayer::send_system_message`. | Library — JSON access fixed |
| `Style.EMPTY.withClickEvent(new ClickEvent(ClickEvent.Action.RUN_COMMAND, "/tpaccept"))` | Prompts show literal `/tpaccept` and `/tpdeny` rather than clickable components. | Library |
| `TeleportDataManager` persistence | `FabricLoader::get_config_dir` plus a version-specific `locations.tsv` under `config/neoteleport`. Homes and warps are instance-wide, not per save. Existing Java JSON locations are not imported. Write a temporary file then rename before publishing edits in memory. | Library |
| `player.teleportTo(targetLevel, x, y, z, yaw, pitch)` | SDK `teleport_to_level` reports acceptance. The port records `/back` and notifies on acceptance; travel can be cancelled or deferred. Exact completion requires a correlated travel result. | Fork |
| `player.kill()` | `/suicide` uses SDK `hurt` with `minecraft:generic_kill`; damage hooks may intervene. A direct player kill operation would avoid that difference. | Fork |

## Verification

`pure-tests/neoteleport.rs` exercises the actual Rust storage and request modules: cooldown and
timeout boundaries, logout, request order, owner isolation, invalid names, malformed snapshots,
limits and reload from disk. CI builds `neoteleport-hmod` together with the library, consumer
and Kapibara. It does not run a game. In a two-player test, check both request directions, denial
and expiration, return after death, cross-dimension travel, operator restrictions, restart and reload.
