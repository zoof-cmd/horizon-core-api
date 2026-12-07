# Porting API: acceptance plan

Use the pinned native SDK (`tools/check-sdk.sh`); game scenarios run only in a disposable profile. A compile check proves a signature, not the game behaviour. Keep native handles and error results where Horizon already has the requested operation.

| Area | Consumer scenario / runtime acceptance |
| --- | --- |
| Interactions | Reject an armor-stand attack without damage; attacks on other mobs pass. Reject block use with `Fail`; do not run its item fallback. Confirm prediction matches the server. |
| Play networking | Register a typed C2S request and S2C acknowledgement. Identify the requester from the server context, not a payload field. Only that player receives the acknowledgement. |
| Player/entity data | Write and read a typed value; observe the selected save, respawn and tracking policies after a reconnect. Private inventory state must never be broadcast to trackers. |
| Resources | On `/reload` read the active packs, including overrides; validate into a temporary value before replacing the consumer's live catalog. An invalid file must not erase the previous catalog. |
| Transfer | Simulated insertion must restore both storage and the cursor. If the destination rejects a move, nothing disappears from the source. Repeat with fluid amounts (not item counts). |
| Client | Rebind a key; show a labeled HUD indicator; append a tooltip and handle a screen event. On a dedicated server, do not request a client host. |
| Content | Register a command, modify a selected loot table and select biomes for a feature. Generate a recipe, a tag and a model offline; load the resulting pack. |
