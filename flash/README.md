# Decoded Classic Flash Games (SWF & ActionScript)

Fetched **30** classic Flash `.swf` files from the Internet Archive Software Library, parsed their binary SWF headers/tags (`tools/flash/swf_decode.py`), and decompiled their ActionScript sources with JPEXS Free Flash Decompiler (`ffdec`).

| # | ID | Title | SWF / VM | Stage | FPS | AS Files | AS Lines | Source |
|---|---|---|---|---|---|---|---|---|
| 1 | `helicopter` | Helicopter Game | v5 AVM1 (AS1/AS2) | 400x300 | 30.0 | 42 | 401 | [helicoptergame_flash](https://archive.org/details/helicoptergame_flash) |
| 2 | `lunar-lander` | Lunar Lander | v8 AVM1 (AS1/AS2) | 800x600 | 24.0 | 288 | 30741 | [flash_lunar-lander](https://archive.org/details/flash_lunar-lander) |
| 3 | `cubefield` | Cubefield | v8 AVM1 (AS1/AS2) | 400x300 | 24.0 | 105 | 7160 | [cubefield_flash](https://archive.org/details/cubefield_flash) |
| 4 | `avalanche` | Avalanche | v8 AVM1 (AS1/AS2) | 550x400 | 45.0 | 93 | 1380 | [avalanche_game](https://archive.org/details/avalanche_game) |
| 5 | `dont-shoot-puppy` | Don't Shoot the Puppy | v7 AVM1 (AS1/AS2) | 500x325 | 12.0 | 81 | 723 | [noshootpuppy_flash](https://archive.org/details/noshootpuppy_flash) |
| 6 | `pingu-throw` | Yeti Sports: Pingu Throw | v6 AVM1 (AS1/AS2) | 650x400 | 33.0 | 53 | 432 | [yetisports1_flash](https://archive.org/details/yetisports1_flash) |
| 7 | `cannon-launch` | Kitten Cannon | v7 AVM1 (AS1/AS2) | 650x400 | 45.0 | 213 | 13283 | [flash_kitten_canons](https://archive.org/details/flash_kitten_canons) |
| 8 | `bowman` | Bowman 2 | v6 AVM1 (AS1/AS2) | 400x300 | 30.0 | 98 | 1322 | [bowman2_flash](https://archive.org/details/bowman2_flash) |
| 9 | `artillery-tanks` | Tanks | v5 AVM1 (AS1/AS2) | 550x400 | 25.0 | 288 | 9781 | [tanks_flashgame](https://archive.org/details/tanks_flashgame) |
| 10 | `line-rider` | Line Rider | v8 AVM1 (AS1/AS2) | 800x600 | 40.0 | 138 | 12664 | [flash_Line_Rider_2](https://archive.org/details/flash_Line_Rider_2) |
| 11 | `fishy` | Fishy! | v6 AVM1 (AS1/AS2) | 550x400 | 30.0 | 68 | 1385 | [flash_fishy](https://archive.org/details/flash_fishy) |
| 12 | `pac-maze` | Pac-Man (Flash) | v6 AVM1 (AS1/AS2) | 360x420 | 21.0 | 58 | 1294 | [pacman_flash_202011](https://archive.org/details/pacman_flash_202011) |
| 13 | `invaders` | Space Invaders (Flash) | v6 AVM1 (AS1/AS2) | 500x410 | 25.0 | 33 | 586 | [space_invaders_flash](https://archive.org/details/space_invaders_flash) |
| 14 | `asteroids` | Asteroids (Flash) | v6 AVM1 (AS1/AS2) | 500x375 | 30.0 | 13 | 788 | [asteroids_swf](https://archive.org/details/asteroids_swf) |
| 15 | `frogger` | Frogger (Flash) | v6 AVM1 (AS1/AS2) | 448x484 | 24.0 | 69 | 1199 | [frogger_swf](https://archive.org/details/frogger_swf) |
| 16 | `curveball` | Curveball | v5 AVM1 (AS1/AS2) | 350x250 | 30.0 | 53 | 1068 | [curveball_flash](https://archive.org/details/curveball_flash) |
| 17 | `jezzball` | JezzBall (Flash) | v8 AVM1 (AS1/AS2) | 550x400 | 25.0 | 45 | 1525 | [jezzballSWF](https://archive.org/details/jezzballSWF) |
| 18 | `pac-xon` | Pac-Xon | v8 AVM1 (AS1/AS2) | 550x400 | 24.0 | 56 | 2800 | [pacxon_swf](https://archive.org/details/pacxon_swf) |
| 19 | `sandwich-stacker` | 625 Sandwich Stacker | v6 AVM1 (AS1/AS2) | 580x320 | 24.0 | 171 | 1494 | [flash_625-sandwich-stacker](https://archive.org/details/flash_625-sandwich-stacker) |
| 20 | `castle-defense` | Defend Your Castle | v6 AVM1 (AS1/AS2) | 550x400 | 30.0 | 160 | 1984 | [defendyourcastle_flash](https://archive.org/details/defendyourcastle_flash) |
| 21 | `bloxorz` | Bloxorz | v8 AVM1 (AS1/AS2) | 550x300 | 36.0 | 355 | 3229 | [bloxors](https://archive.org/details/bloxors) |
| 22 | `cursor-ten` | Cursor*10 | v9 AVM1 (AS1/AS2) | 550x400 | 30.0 | 53 | 652 | [cursor10_flash](https://archive.org/details/cursor10_flash) |
| 23 | `bubble-shooter` | Bubble Shooter | v5 AVM1 (AS1/AS2) | 800x600 | 100.0 | 169 | 2477 | [bubble-shooter_swf](https://archive.org/details/bubble-shooter_swf) |
| 24 | `tetromino` | Flash Tetris | v6 AVM1 (AS1/AS2) | 382x380 | 18.0 | 19 | 639 | [flash-tetris](https://archive.org/details/flash-tetris) |
| 25 | `river-crossing` | Cannibals & Missionaries | v5 AVM1 (AS1/AS2) | 450x240 | 12.0 | 380 | 3388 | [cannibals-missioneries](https://archive.org/details/cannibals-missioneries) |
| 26 | `simon-says` | Simon (Flash) | v5 AVM1 (AS1/AS2) | 500x400 | 20.0 | 42 | 224 | [1100_simon](https://archive.org/details/1100_simon) |
| 27 | `hardest-game` | The World's Hardest Game | v8 AVM1 (AS1/AS2) | 550x400 | 30.0 | 327 | 5312 | [worlds-hardest-game](https://archive.org/details/worlds-hardest-game) |
| 28 | `red-remover` | Red Remover | v9 AVM2 (AS3) | 640x480 | 40.0 | 140 | 24816 | [redremover_flash](https://archive.org/details/redremover_flash) |
| 29 | `field-td` | Desktop Tower Defense | v8 AVM1 (AS1/AS2) | 700x500 | 32.0 | 133 | 7669 | [desktop-tower-defence_flash](https://archive.org/details/desktop-tower-defence_flash) |
| 30 | `balloon-td` | Bloons Tower Defense | v8 AVM1 (AS1/AS2) | 640x480 | 40.0 | 157 | 4347 | [BTD1_flash](https://archive.org/details/BTD1_flash) |
