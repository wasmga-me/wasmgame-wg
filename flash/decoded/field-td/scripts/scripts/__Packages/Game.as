class Game
{
   var NoDart;
   var NoFrost;
   var NoPellet;
   var NoSquirt;
   var NoSwarm;
   var bountyField;
   var btnNextLevel;
   var cTick;
   var cellCols;
   var cellRows;
   var cells;
   var cg;
   var clientID;
   var creepCount;
   var creepCountLR;
   var creepCountUD;
   var creepDied;
   var creepField;
   var creepKills;
   var creeps;
   var currentLevelTime;
   var currentWave;
   var difficulty;
   var effectsField;
   var endCellLR;
   var endCellUD;
   var endCellsLR;
   var endCellsUD;
   var endTime;
   var endX;
   var endY;
   var expLevel;
   var fcount;
   var finished;
   var floodPath;
   var flyingCreeps;
   var fpsTime;
   var gameSent;
   var gameState;
   var gold;
   var gridField;
   var gridOn;
   var gridSize;
   var groundField;
   var host;
   var infChal;
   var infoPanel;
   var inited;
   var level;
   var levelBar;
   var levelBarHighlight;
   var levelBonus;
   var levelTime;
   var lives;
   var mapMode;
   var midCol;
   var midRow;
   var mpPanel;
   var muted;
   var netComms;
   var newLevelTick;
   var onlySpawn;
   var openingEndCol;
   var openingEndRow;
   var openingStartCol;
   var openingStartRow;
   var pathFinder;
   var pathID;
   var pauseField;
   var pauseTime;
   var score;
   var shiftDown;
   var shotField;
   var speedChal;
   var startCellLR;
   var startCellUD;
   var startTime;
   var startX;
   var startY;
   var tTick;
   var tick;
   var timeToLevel;
   var topMenu;
   var towerField;
   var towers;
   var upgradePanel;
   var useComms;
   var waves;
   function Game()
   {
      this.useComms = false;
      if(this.host == undefined)
      {
         this.host = true;
      }
      if(this.useComms)
      {
         this.netComms = new NetComms();
         trace("COMMS ON");
         this.clientID = !this.host ? 2 : 1;
         this.netComms.game = this;
         this.netComms.clientID = 1;
         this.useComms = false;
      }
      this.topMenu = _root.Interface.topMenu;
      this.infoPanel = _root.Interface.infoPanel;
      this.upgradePanel = _root.Interface.upgradePanel;
      this.mpPanel = _root.mpPanel;
      this.mpPanel.btnACK._visible = false;
      this.mpPanel._visible = false;
      this.levelBar = _root.Interface.levelBar;
      this.levelBarHighlight = _root.Interface.levelBarHighlight;
      this.btnNextLevel = _root.Interface.btnNextLevel;
      this.creeps = [];
      this.creepCount = 0;
      this.pathFinder = new PathFinder();
      this.pathID = 1;
      this.floodPath = new FloodPath();
      this.groundField = _root.createEmptyMovieClip("groundField",1);
      this.towerField = _root.createEmptyMovieClip("towerField",2);
      this.creepField = _root.createEmptyMovieClip("creepField",3);
      this.shotField = _root.createEmptyMovieClip("shotField",4);
      this.effectsField = _root.createEmptyMovieClip("effectsField",6);
      this.bountyField = _root.createEmptyMovieClip("bountyField",7);
      this.gridField = _root.attachMovie("Grid","gridField",10);
      this.pauseField = _root.Interface.attachMovie("PauseOverlay","pauseField",100);
      this.gameState = 0;
      this.expLevel = 0;
      this.muted = false;
      this.inited = false;
      this.difficulty = 0;
      this.gridOn = false;
      this.speedChal = false;
      this.gameSent = false;
      this.mapMode = 0;
   }
   function ShowACK()
   {
      this.mpPanel.btnACK._visible = true;
   }
   function KeyPress(code)
   {
      if(this.gameState > 1 || this.gameState < 0)
      {
         if(this.gameState == 2 && code == 32)
         {
            this.Resume();
         }
         return undefined;
      }
      switch(code)
      {
         case 32:
            if(this.gameState == 1)
            {
               this.Pause();
            }
            break;
         case 78:
            if(this.btnNextLevel._visible)
            {
               this.SendNextLevel();
            }
            break;
         case 85:
            if(this.upgradePanel.tower && this.upgradePanel.upgradeButton._visible && !this.infoPanel.tower.dragged)
            {
               if(this.gameState == 1)
               {
                  this.upgradePanel.Upgrade();
               }
               else
               {
                  this.UpgradeSelectedTower(true);
                  this.SelectCell(this.upgradePanel.tower.topLeftCell.row,this.upgradePanel.tower.topLeftCell.col);
               }
            }
            break;
         case 83:
            if(this.infoPanel.tower && !this.infoPanel.tower.dragged)
            {
               this.SellSelectedTower();
            }
            break;
         case 48:
            this.CancelSelect();
            break;
         case 49:
            if(!this.NoPellet)
            {
               this.AddTower(1,true);
            }
            break;
         case 50:
            if(!this.NoSquirt)
            {
               this.AddTower(3,true);
            }
            break;
         case 51:
            if(!this.NoDart)
            {
               this.AddTower(2,true);
            }
            break;
         case 52:
            if(!this.NoSwarm)
            {
               this.AddTower(4,true);
            }
            break;
         case 53:
            if(!this.NoFrost)
            {
               this.AddTower(5,true);
            }
            break;
         case 54:
            this.AddTower(6,true);
         default:
            return;
      }
   }
   function ShowStart()
   {
      if(this.inited)
      {
         this.endTime = this.GetTime();
         this.Reset();
      }
      this.gameState = -1;
      this.pauseField._visible = false;
      _root.scoreBoard._visible = false;
      _root.Interface.blockingPopup._visible = false;
      _root.startPanel.Show();
      _root.Interface.bottomBar.levelBarHighlight._visible = false;
      this.levelBar.Clear();
      this.levelBar._visible = false;
      this.levelBarHighlight._visible = false;
      this.ResetChallengeMode();
      this.SetChallengeMode();
      this.ToggleGrid(false);
   }
   function Init()
   {
      var _loc3_;
      this.InitMap();
      this.InitWaves();
      this.InitTowers();
      this.levelBar.CreateLevels(this.waves);
      _root.Interface.bottomBar.levelBarHighlight._visible = true;
      switch(this.difficulty)
      {
         case 1:
            _loc3_ = "Easy Mode";
            break;
         case 2:
            _loc3_ = "Normal Mode";
            break;
         case 3:
            _loc3_ = "Hard Mode";
            break;
         case 4:
            _loc3_ = "Challenge Mode";
            break;
         case 5:
            _loc3_ = "Fun Mode";
      }
      _root.Interface.difficulty.diff.text = _loc3_;
      this.SetChallengeMode();
      this.Reset();
      this.ToggleGrid(true);
      this.inited = true;
      this.gameState = 0;
      if(this.speedChal)
      {
         this.Start();
      }
   }
   function ResetChallengeMode()
   {
      this.NoPellet = false;
      this.NoSquirt = false;
      this.NoDart = false;
      this.NoSwarm = false;
      this.NoFrost = false;
      this.speedChal = false;
      this.infChal = false;
      this.mapMode = 0;
      this.onlySpawn = false;
   }
   function SetChallengeMode()
   {
      _root.Interface.btnPellet._visible = !this.NoPellet;
      _root.Interface.btnSquirt._visible = !this.NoSquirt;
      _root.Interface.btnDart._visible = !this.NoDart;
      _root.Interface.btnSwarm._visible = !this.NoSwarm;
      _root.Interface.btnFrost._visible = !this.NoFrost;
   }
   function Reset()
   {
      if(this.gameState > 0)
      {
         this.SendGame();
      }
      this.tick = 0;
      this.tTick = 0;
      this.fcount = 0;
      if(this.useComms)
      {
         this.netComms.Reset();
         this.cTick = 0;
      }
      this.gold = 80;
      this.levelBonus = 0;
      this.level = 0;
      this.lives = 20;
      this.creepKills = 0;
      this.timeToLevel = 1;
      this.currentLevelTime = this.timeToLevel;
      if(this.difficulty == 1)
      {
         this.levelTime = 35;
      }
      else
      {
         this.levelTime = 25;
      }
      this.btnNextLevel._visible = true;
      this.score = 0;
      this.topMenu.score.text = 0;
      _root.scoreBoard._visible = false;
      this.CancelSelect();
      this.ClearShots();
      this.ClearCreeps();
      this.ClearEffects();
      this.ClearTowers();
      var _loc3_;
      if(this.cells.length > 0)
      {
         this.CreateCellArray();
         if(this.floodPath != undefined)
         {
            _loc3_ = this.GetTime();
            this.MakeFloodPath(true);
            this.MakeFloodPath(false);
         }
      }
      this.topMenu.lives.text = this.lives;
      this.topMenu.kills.text = 0;
      this.topMenu.timeleft.text = this.timeToLevel;
      this.topMenu.gold.text = this.gold;
      this.finished = false;
      this.gameState = 0;
      _root.Interface.topMenu.btnStart.msg.text = "START";
      this.pauseField._visible = false;
      this.levelBar.Reset();
      this.levelBar._visible = true;
   }
   function MakeFloodPath(LR)
   {
      trace("flood:" + LR);
      return this.floodPath.Go(this.cells,!LR ? this.startCellUD : this.startCellLR,!LR ? this.endCellsUD : this.endCellsLR,LR);
   }
   function GetTime()
   {
      var _loc1_ = new Date();
      return _loc1_.getTime();
   }
   function Start()
   {
      this.startTime = this.GetTime();
      this.gameState = 1;
      if(this.infoPanel.tower)
      {
         this.SelectCell(this.infoPanel.tower.topLeftCell.row,this.infoPanel.tower.topLeftCell.col);
      }
      _root.Interface.topMenu.btnStart.msg.text = "PAUSE";
      this.levelBar.SetLevel(-1,this.timeToLevel,false);
      this.levelBarHighlight._visible = true;
      this.gameSent = false;
   }
   function Pause()
   {
      this.gameState = 2;
      _root.Interface.topMenu.btnStart.msg.text = "RESUME";
      this.pauseField.Show();
      this.pauseTime = this.GetTime();
   }
   function Resume()
   {
      if(this.gameState = 2)
      {
         this.gameState = 1;
      }
      _root.Interface.topMenu.btnStart.msg.text = "PAUSE";
      this.pauseField.Hide();
      this.startTime += this.GetTime() - this.pauseTime;
   }
   function GetLowestCreepLevel()
   {
      var _loc4_ = 100;
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < this.creeps.length)
      {
         _loc3_ = this.creeps[_loc2_];
         if(_loc3_.level < _loc4_)
         {
            _loc4_ = _loc3_.level;
         }
         _loc2_ = _loc2_ + 1;
      }
      return _loc4_;
   }
   function ShowFinish()
   {
      this.endTime = this.GetTime();
      this.CancelSelect();
      this.gameState = 3;
      this.FilterCreeps();
      if(this.level > 50 && this.infChal)
      {
         this.level = this.GetLowestCreepLevel();
         this.finished = true;
      }
      else
      {
         this.finished = this.finished && this.creeps.length == 0;
         if(this.finished)
         {
            this.score += this.lives * 25;
            this.score += this.levelBonus;
         }
         this.finished = this.finished && this.lives > 0;
      }
      _root.scoreBoard.SetScore(this.score,this.difficulty,this.finished);
      if(this.score > 5000 && this.difficulty > 1)
      {
         this.PlaySound("ivor.wav");
      }
      this.SendGame();
   }
   function ToggleGrid(tf)
   {
      this.CancelSelect();
      if(tf != undefined)
      {
         this.gridOn = tf;
      }
      else
      {
         this.gridOn = !this.gridOn;
      }
      this.gridField.ToggleGrid();
      if(this.gridOn)
      {
         _root.Interface.btnGrid.msg.text = "NO GRID";
      }
      else
      {
         _root.Interface.btnGrid.msg.text = "GRID";
      }
   }
   function CommTick()
   {
      if(this.useComms)
      {
         this.fcount++;
         if(++this.cTick == 18)
         {
            this.cTick = 1;
            this.netComms.ServerLoad(this.fcount);
            this.netComms.ServerSend(this.fcount);
         }
         this.netComms.FrameTick(this.fcount);
      }
   }
   function FrameTick()
   {
      if(this.gameState == 1)
      {
         if(++this.tick > 24)
         {
            this.tick = 1;
            this.Tick();
            this.fpsTime = this.GetTime();
         }
         if(++this.tTick == 6)
         {
            this.tTick = 1;
            this.AssignTowerTargets();
         }
         if(this.newLevelTick > 0)
         {
            this.newLevelTick--;
            this.PlaySound("LETSGO.WAV");
         }
      }
   }
   function Tick()
   {
      if(this.creepDied)
      {
         this.FilterCreeps();
      }
      this.creepDied = false;
      if(this.finished && this.creeps.length == 0)
      {
         this.ShowFinish();
      }
      if(!this.finished)
      {
         this.timeToLevel--;
         if(this.timeToLevel == 0)
         {
            this.NextLevel();
         }
         this.topMenu.timeleft.text = this.timeToLevel;
      }
   }
   function AssignTowerTargets()
   {
      this.flyingCreeps = false;
      var _loc10_ = 0;
      var _loc2_;
      var _loc8_;
      var _loc5_;
      var _loc4_;
      var _loc3_;
      var _loc7_;
      var _loc6_;
      var _loc9_;
      while(_loc10_ < this.creeps.length)
      {
         _loc2_ = this.creeps[_loc10_];
         if(_loc2_._x >= this.startX && _loc2_._x <= this.endX && _loc2_._y >= this.startY && _loc2_._y <= this.endY)
         {
            _loc8_ = _loc2_.cCell;
            if(_loc2_.flying)
            {
               _loc8_ = this.cells[int((_loc2_._y - this.startY) / this.gridSize)][int((_loc2_._x - this.startX) / this.gridSize)];
               this.flyingCreeps = true;
            }
            if(_loc8_)
            {
               _loc5_ = 0;
               while(_loc5_ < _loc8_.rangeTowers.length)
               {
                  _loc4_ = _loc8_.rangeTowers[_loc5_];
                  _loc3_ = _loc4_.tower;
                  if(!_loc3_.target)
                  {
                     if(_loc3_.TargetValid(_loc2_))
                     {
                        if(!_loc4_.partial)
                        {
                           _loc3_.target = _loc2_;
                        }
                        else
                        {
                           _loc7_ = _loc4_.tower._x - _loc2_._x;
                           _loc6_ = _loc4_.tower._y - _loc2_._y;
                           _loc9_ = Math.sqrt(_loc7_ * _loc7_ + _loc6_ * _loc6_);
                           if(_loc9_ <= _loc3_.range)
                           {
                              _loc3_.target = _loc2_;
                           }
                        }
                     }
                  }
                  _loc5_ = _loc5_ + 1;
               }
            }
         }
         _loc10_ = _loc10_ + 1;
      }
   }
   function ModifyTowerRangeBox(t, addtower)
   {
      var _loc20_ = int(t.range / this.gridSize) + 1;
      var _loc18_ = t.topLeftCell;
      var _loc14_ = _loc18_.left + this.gridSize;
      var _loc13_ = _loc18_.top + this.gridSize;
      var _loc19_ = _loc18_.row - _loc20_;
      var _loc17_ = _loc18_.row + _loc20_ + 1;
      var _loc15_ = _loc18_.col - _loc20_;
      var _loc12_ = _loc18_.col + _loc20_ + 1;
      var _loc9_ = _loc19_;
      var _loc3_;
      var _loc2_;
      var _loc11_;
      var _loc10_;
      var _loc6_;
      var _loc5_;
      var _loc7_;
      var _loc8_;
      while(_loc9_ < _loc17_)
      {
         _loc3_ = _loc15_;
         while(_loc3_ < _loc12_)
         {
            _loc2_ = this.cells[_loc9_][_loc3_];
            _loc11_ = _loc2_.left + this.gridSize / 2;
            _loc10_ = _loc2_.top + this.gridSize / 2;
            _loc6_ = _loc14_ - _loc11_;
            _loc5_ = _loc13_ - _loc10_;
            _loc7_ = Math.sqrt(_loc6_ * _loc6_ + _loc5_ * _loc5_);
            if(_loc7_ <= t.range)
            {
               if(addtower)
               {
                  _loc8_ = _loc7_ > t.range - this.gridSize;
                  _loc2_.AddRangeTower(t,_loc8_);
               }
               else
               {
                  _loc2_.RemoveRangeTower(t);
               }
            }
            _loc3_ = _loc3_ + 1;
         }
         _loc9_ = _loc9_ + 1;
      }
      this.gridField.DrawGrid();
   }
   function TowerButtonRollover(type, btn)
   {
      if(this.gameState == -1)
      {
         return undefined;
      }
      this.infoPanel.SetTowerInfo(this.towers[type][1],btn);
      if(int(this.towers[type][1].cost) > this.gold)
      {
         btn.filters = [new flash.filters.GlowFilter(10027008,0.8,10,10,2,3)];
      }
      else
      {
         btn.filters = [new flash.filters.GlowFilter(39168,0.8,10,10,2,3)];
      }
   }
   function SelectCreep(c)
   {
      if(this.gameState > 1)
      {
         return undefined;
      }
      if(c)
      {
         this.CancelSelect();
         this.infoPanel.SetCreep(c);
      }
      else
      {
         this.CancelSelect();
      }
   }
   function SelectCell(cellRow, cellCol)
   {
      var _loc2_ = this.cells[cellRow][cellCol];
      if(this.gameState > 1)
      {
         return undefined;
      }
      var _loc3_;
      if(_loc2_.tower)
      {
         this.CancelSelect();
         this.gridField.SelectTower(_loc2_.tower);
         this.infoPanel.SetTower(_loc2_.tower);
         if(_loc2_.tower.level < 6)
         {
            _loc3_ = this.towers[_loc2_.tower.towerType][_loc2_.tower.level + 1];
            this.upgradePanel.SetTower(_loc2_.tower,_loc3_);
            _loc2_.tower.SetSelected(true);
            this.gridField.SelectTower(_loc2_.tower);
         }
      }
      else if(cellCol >= 0 && cellCol < this.cellCols && cellRow >= 0 && cellRow < this.cellRows)
      {
         this.CancelSelect();
      }
   }
   function CancelSelect()
   {
      var _loc3_;
      if(this.gridField.dragTower)
      {
         _loc3_ = this.gridField.dragTower;
         this.gridField.StopFollowTower();
         removeMovieClip(_loc3_);
         this.infoPanel.Cancel();
      }
      else if(this.infoPanel.tower)
      {
         _loc3_ = this.infoPanel.tower;
         this.infoPanel.Cancel();
         this.upgradePanel.Cancel();
         this.gridField.CancelSelect();
      }
      else if(this.infoPanel.creep)
      {
         this.infoPanel.Cancel();
      }
      if(_loc3_)
      {
         _loc3_.SetSelected(false);
      }
      if(_root.Interface.blockingPopup._visible)
      {
         _root.Interface.blockingPopup.Hide();
      }
   }
   function UpgradeSelectedTower(quick)
   {
      var _loc2_ = this.upgradePanel.tower;
      var _loc3_ = this.upgradePanel.towerObject;
      if(_loc2_ && _loc3_)
      {
         this.AdjustGold(- (int(_loc3_.cost) - _loc2_.cost));
         _loc2_.Upgrade(_loc3_);
         if(quick)
         {
            _loc2_.ApplyUpgrade();
         }
      }
   }
   function SellSelectedTower()
   {
      var _loc3_ = this.infoPanel.tower;
      var _loc4_;
      this.AdjustGold(int(_loc3_.cost * 0.75));
      var _loc5_ = 0;
      var _loc2_;
      while(_loc5_ < _loc3_.size)
      {
         _loc2_ = 0;
         while(_loc2_ < _loc3_.size)
         {
            _loc4_ = this.cells[_loc3_.topLeftCell.row + _loc5_][_loc3_.topLeftCell.col + _loc2_];
            _loc4_.tower = undefined;
            _loc4_.cost = 1;
            _loc2_ = _loc2_ + 1;
         }
         _loc5_ = _loc5_ + 1;
      }
      _loc3_.SetSelected(false);
      this.ModifyTowerRangeBox(_loc3_,false);
      _loc3_.topLeftCell = undefined;
      this.infoPanel.Cancel();
      this.upgradePanel.Cancel();
      this.gridField.CancelSelect();
      var _loc6_ = 0;
      if(this.level > 9)
      {
         _loc6_ = - int(this.level / 2);
      }
      if(_loc6_ < -25)
      {
         _loc6_ = -25;
      }
      var _loc7_;
      if(_loc6_ < 0 && !this.infChal)
      {
         this.AdjustScore(_loc6_);
         _loc7_ = this.bountyField.getNextHighestDepth();
         this.bountyField.attachMovie("Bounty","bounty" + _loc7_,_loc7_,{_x:_loc3_._x,_y:_loc3_._y - 10,num:_loc6_});
      }
      removeMovieClip(_loc3_);
      this.PlaySound("Kaching.wav");
      this.FilterCreeps();
      this.MakeFloodPath(true);
      if(this.difficulty > 1)
      {
         this.MakeFloodPath(false);
      }
   }
   function CellHitTest(cellRow, cellCol, t)
   {
      var _loc3_;
      var _loc4_ = 0;
      var _loc5_;
      var _loc2_;
      if(this.gold >= t.cost)
      {
         _loc5_ = 0;
         while(_loc5_ < t.size)
         {
            _loc2_ = 0;
            while(_loc2_ < t.size)
            {
               _loc3_ = this.cells[cellRow + _loc5_][cellCol + _loc2_];
               if(_loc3_.cost == 0)
               {
                  _loc4_ = 2;
                  break;
               }
               if(_loc3_.creepCount > 0)
               {
                  _loc4_ = 3;
                  break;
               }
               if(_loc3_.barrier)
               {
                  _loc4_ = 4;
                  break;
               }
               _loc2_ = _loc2_ + 1;
            }
            if(_loc4_ > 0)
            {
               break;
            }
            _loc5_ = _loc5_ + 1;
         }
      }
      else
      {
         _loc4_ = 1;
      }
      return _loc4_;
   }
   function DropTower(t, c)
   {
      if(this.useComms)
      {
         this.netComms.AddCommand(this.fcount,this.fcount + 24,"AT" + t.towerType + t.level + this.PadNumber(c.row,2) + this.PadNumber(c.col,2));
         this.infoPanel.Cancel();
         this.gridField.StopFollowTower();
         this.AdjustGold(- t.cost);
         if(this.shiftDown)
         {
            this.AddTower(t.towerType,true);
         }
      }
      else
      {
         this.gridField.HighlightCell();
         if(this.gridField.hitTest == 0 && this.gameState < 2)
         {
            this.PlaceTower(t,c);
         }
      }
   }
   function PlaceTowerFromComms(cmd)
   {
      var _loc9_ = int(cmd.substr(0,1));
      var _loc10_ = int(cmd.substr(1,1));
      var _loc7_ = int(cmd.substr(2,2));
      var _loc8_ = int(cmd.substr(4,2));
      var _loc5_ = this.cells[_loc7_][_loc8_];
      var _loc3_ = this.towerField.getNextHighestDepth();
      var _loc6_;
      var _loc2_ = this.towers[_loc9_][_loc10_];
      if(_loc3_ == 0)
      {
         _loc3_ = 1;
      }
      this.towerField.attachMovie("Tower","tower" + _loc3_,_loc3_,{id:_loc3_,creeps:this.creeps,level:_loc2_.level,towerName:_loc2_.towerName,desc:_loc2_.desc,cost:int(_loc2_.cost),towerType:_loc2_.towerType,hitRate:_loc2_.hitRate,range:_loc2_.range,damage:_loc2_.damage,splash:_loc2_.splash,slow:_loc2_.slow,rotating:_loc2_.rotating,dragged:false});
      _loc6_ = this.towerField["tower" + _loc3_];
      this.PlaceTower(_loc6_,_loc5_);
   }
   function PlaceTower(t, c)
   {
      var _loc8_ = [];
      var _loc4_;
      var _loc13_ = false;
      var _loc12_ = false;
      var _loc14_;
      var _loc6_ = 0;
      var _loc3_;
      while(_loc6_ < t.size)
      {
         _loc3_ = 0;
         while(_loc3_ < t.size)
         {
            _loc4_ = this.cells[c.row + _loc6_][c.col + _loc3_];
            _loc8_.push(_loc4_);
            _loc4_.tower = t;
            _loc4_.cost = 0;
            _loc3_ = _loc3_ + 1;
         }
         _loc6_ = _loc6_ + 1;
      }
      this.FilterCreeps();
      var _loc11_ = this.GetTime();
      var _loc10_ = this.MakeFloodPath(true);
      if(this.difficulty > 1)
      {
         _loc10_ = _loc10_ && this.MakeFloodPath(false);
      }
      var _loc7_;
      if(!_loc10_)
      {
         _loc7_ = 0;
         while(_loc7_ < _loc8_.length)
         {
            _loc8_[_loc7_].cost = 1;
            _loc8_[_loc7_].tower = undefined;
            _loc7_ = _loc7_ + 1;
         }
         this.PlaySound("X.wav");
         _root.Interface.blockingPopup.Show();
         return undefined;
      }
      trace("ms" + (this.GetTime() - _loc11_));
      t.topLeftCell = c;
      t._x = c.left + this.gridSize;
      t._y = c.top + this.gridSize;
      t._visible = true;
      t.SetRotation();
      this.ModifyTowerRangeBox(t,true);
      this.AdjustGold(- t.cost);
      this.PlaySound("scratch.wav");
      this.infoPanel.Cancel();
      this.gridField.StopFollowTower();
      if(this.shiftDown)
      {
         this.AddTower(t.towerType,true);
      }
   }
   function BuildCreepPaths(LR)
   {
      var _loc2_;
      var _loc3_;
      this.pathID++;
      this.ClearPath(LR);
      this.MakePath(LR);
      var _loc4_ = 0;
      while(_loc4_ < this.creepField.getNextHighestDepth())
      {
         _loc2_ = this.creepField["creep" + _loc4_];
         if(_loc2_ && !_loc2_.flying && !_loc2_.dead)
         {
            if(_loc2_.entering)
            {
               _loc3_ = _loc2_.startCell;
            }
            else
            {
               _loc3_ = _loc2_.cCell;
            }
            if(_loc3_)
            {
               if(LR && _loc2_.LR && _loc3_.nextCellLR == undefined || !LR && !_loc2_.LR && _loc3_.nextCellUD == undefined)
               {
                  if(!this.MakePathFromCell(_loc3_,_loc2_.LR))
                  {
                     if(_loc2_.entering)
                     {
                        _loc2_.flying = true;
                        _loc2_.forcedFly = true;
                     }
                     else
                     {
                        _loc2_.SetFlying();
                        _loc2_.forcedFly = true;
                     }
                  }
               }
            }
         }
         _loc4_ = _loc4_ + 1;
      }
   }
   function ClearPath(LR)
   {
      var _loc4_ = 0;
      var _loc2_;
      var _loc3_;
      while(_loc4_ < this.cellRows)
      {
         _loc2_ = 0;
         while(_loc2_ < this.cellCols)
         {
            _loc3_ = this.cells[_loc4_][_loc2_];
            _loc3_.ClearPath(LR);
            _loc2_ = _loc2_ + 1;
         }
         _loc4_ = _loc4_ + 1;
      }
   }
   function PlayButtonSound()
   {
      this.PlaySound("CHANGEOP.WAV");
   }
   function PlaySound(wav)
   {
      var _loc2_;
      if(!this.muted)
      {
         _loc2_ = new Sound();
         _loc2_.attachSound(wav);
         _loc2_.start();
      }
   }
   function AdjustGold(byVal)
   {
      this.gold += byVal;
      this.topMenu.gold.text = this.gold;
      this.infoPanel.CheckGold();
      this.upgradePanel.CheckGold();
      this.gridField.CheckGold();
      this.cg += byVal;
      if(isNaN(this.gold) || this.gold == undefined || this.cg < 0)
      {
         this.gameState = 3;
      }
   }
   function AdjustScore(byVal)
   {
      this.score += byVal;
      if(this.levelBonus > 0)
      {
         this.topMenu.score.text = this.score + "+" + this.levelBonus;
      }
      else
      {
         this.topMenu.score.text = this.score;
      }
   }
   function AddTower(type, drag)
   {
      var _loc3_ = this.towerField.getNextHighestDepth();
      var _loc4_;
      var _loc2_ = this.towers[type][1];
      this.CancelSelect();
      if(_loc3_ == 0)
      {
         _loc3_ = 1;
      }
      this.towerField.attachMovie("Tower","tower" + _loc3_,_loc3_,{id:_loc3_,creeps:this.creeps,level:_loc2_.level,towerName:_loc2_.towerName,desc:_loc2_.desc,cost:int(_loc2_.cost),towerType:_loc2_.towerType,hitRate:_loc2_.hitRate,range:_loc2_.range,damage:_loc2_.damage,splash:_loc2_.splash,slow:_loc2_.slow,bash:_loc2_.bash,rotating:_loc2_.rotating,dragged:drag});
      _loc4_ = this.towerField["tower" + _loc3_];
      if(drag)
      {
         this.gridField.FollowTower(_loc4_);
      }
      this.infoPanel.SetTower(_loc4_);
   }
   function MakePathFromCell(c, LR)
   {
      var _loc2_;
      if(LR)
      {
         _loc2_ = this.pathFinder.FindPath(this.cells,c.row,c.col,this.midRow,this.cellCols - 1);
         if(_loc2_ == undefined)
         {
            return false;
         }
         this.StorePath(_loc2_,true,false);
         return true;
      }
      _loc2_ = this.pathFinder.FindPath(this.cells,c.row,c.col,this.cellRows - 1,this.midCol);
      if(_loc2_ == undefined)
      {
         return false;
      }
      this.StorePath(_loc2_,false,false);
      return true;
   }
   function CheckPath(LR)
   {
      var _loc2_;
      if(LR)
      {
         _loc2_ = this.pathFinder.FindPath(this.cells,this.midRow,0,this.midRow,this.cellCols - 1);
      }
      else
      {
         _loc2_ = this.pathFinder.FindPath(this.cells,0,this.midCol,this.cellRows - 1,this.midCol);
      }
      return _loc2_ != undefined;
   }
   function MakePath(LR, force)
   {
      var _loc2_;
      this.pathID++;
      if(LR)
      {
         _loc2_ = this.pathFinder.FindPath(this.cells,this.midRow,0,this.midRow,this.cellCols - 1);
      }
      else
      {
         _loc2_ = this.pathFinder.FindPath(this.cells,0,this.midCol,this.cellRows - 1,this.midCol);
      }
      if(_loc2_ != undefined)
      {
         this.StorePath(_loc2_,LR,force);
         return true;
      }
      return false;
   }
   function SendGame()
   {
      var _loc5_ = this.endTime - this.startTime;
      if(this.gameSent)
      {
         return undefined;
      }
      if(_loc5_ < 20 || this.level < 3)
      {
         return undefined;
      }
      var _loc3_ = new LoadVars();
      _loc3_.onLoad = function(success)
      {
         if(success)
         {
            trace("ok sent");
         }
         else
         {
            trace("Error not sent");
         }
      };
      var _loc4_ = this.GetMapString();
      var _loc2_ = this.GetURLArgs(_loc4_,"");
      trace("http://www.handdrawngames.com/DesktopTD/addgame.asp?" + _loc2_);
      _loc3_.load("http://www.handdrawngames.com/DesktopTD/addgame.asp?" + _loc2_);
      this.gameSent = true;
   }
   function SendScore(pn)
   {
      var _loc3_ = this.GetMapString();
      var _loc2_ = this.GetURLArgs(_loc3_,pn);
      trace("TEST ADDSCORE");
      getURL("http://www.handdrawngames.com/DesktopTD/AddScore.asp?" + _loc2_,"_self");
      trace("http://www.handdrawngames.com/DesktopTD/AddScore.asp?" + _loc2_);
   }
   function GetURLArgs(map, pn)
   {
      var _loc5_ = this.endTime - this.startTime;
      var _loc3_;
      if(this.speedChal)
      {
         _loc3_ = "210000";
      }
      else if(this.infChal)
      {
         _loc3_ = "310000";
      }
      else if(this.mapMode == 1)
      {
         _loc3_ = "410000";
      }
      else if(this.mapMode == 2)
      {
         _loc3_ = "420000";
      }
      else if(this.onlySpawn)
      {
         _loc3_ = "440000";
      }
      else
      {
         _loc3_ = "1" + int(this.NoPellet) + int(this.NoSquirt) + int(this.NoDart) + int(this.NoSwarm) + int(this.NoFrost);
      }
      var _loc2_ = "v=2&t=" + _loc5_ + "&d=" + this.difficulty + "&s=" + this.score + "&l=" + this.lives + "&c=" + _loc3_ + "&cr=" + this.creepKills + "&lv=" + this.level;
      if(pn.length > 0)
      {
         _loc2_ = _loc2_ + "&n=" + escape(pn);
      }
      _loc2_ = _loc2_ + "&m=" + map;
      var _loc4_ = new md5();
      var _loc6_ = _loc4_.hash(_loc2_ + "p" + "s" + "p" + "2007");
      _loc2_ = _loc2_ + "&md5=" + _loc6_;
      return _loc2_;
   }
   function AddExplosion(type, posX, posY, dx, dy)
   {
      var _loc15_ = 2;
      var _loc14_ = 0;
      var _loc3_ = 5;
      var _loc7_ = 8;
      var _loc8_;
      switch(type)
      {
         case 1:
            this.PlaySound("bop.wav");
            break;
         case 2:
            _loc15_ = 5;
            _loc3_ = 8;
            break;
         case 3:
            dx = (- dx) * 2;
            dy = (- dy) * 2;
            _loc15_ = 4;
            break;
         default:
            return undefined;
      }
      _loc3_ = Math.random() * _loc3_ + _loc3_ / 2;
      var _loc2_ = 0;
      var _loc4_;
      while(_loc2_ < _loc15_)
      {
         _loc4_ = {frame:type,ticks:_loc7_,_x:posX,_y:posY,xVel:Math.random() * _loc3_ - _loc3_ / 2,yVel:Math.random() * _loc3_ - _loc3_ / 2,dx:dx,dy:dy,rotate:_loc14_,deaccel:_loc8_};
         this.effectsField.attachMovie("Fragment","fragment" + (this.expLevel + _loc2_),this.expLevel + _loc2_,_loc4_);
         _loc2_ = _loc2_ + 1;
      }
      this.expLevel += _loc15_;
      if(this.expLevel > 100)
      {
         this.expLevel = 0;
      }
   }
   function GetMapString()
   {
      var _loc9_ = "v1:" + this.cellRows + ":" + this.cellCols + ":";
      var _loc4_ = [];
      var _loc8_ = 0;
      var _loc5_;
      var _loc3_;
      var _loc6_;
      var _loc2_;
      while(_loc8_ < this.cellRows)
      {
         _loc5_ = 0;
         while(_loc5_ < this.cellCols)
         {
            _loc3_ = this.cells[_loc8_][_loc5_];
            if(_loc3_.tower)
            {
               _loc6_ = true;
               _loc2_ = 0;
               while(_loc2_ < _loc4_.length)
               {
                  if(_loc4_[_loc2_].topLeftCell.row == _loc3_.tower.topLeftCell.row && _loc4_[_loc2_].topLeftCell.col == _loc3_.tower.topLeftCell.col)
                  {
                     _loc6_ = false;
                     break;
                  }
                  _loc2_ = _loc2_ + 1;
               }
               if(_loc6_)
               {
                  _loc4_.push(_loc3_.tower);
               }
            }
            _loc5_ = _loc5_ + 1;
         }
         _loc8_ = _loc8_ + 1;
      }
      _loc8_ = 0;
      var _loc7_;
      while(_loc8_ < _loc4_.length)
      {
         _loc7_ = _loc4_[_loc8_];
         _loc9_ = _loc9_.concat(this.PadNumber(_loc7_.topLeftCell.row,2),this.PadNumber(_loc7_.topLeftCell.col,2),_loc7_.towerType,_loc7_.level);
         _loc8_ = _loc8_ + 1;
      }
      return _loc9_;
   }
   function PadNumber(num, chars)
   {
      var _loc2_ = "" + num;
      var _loc1_ = 0;
      while(_loc1_ < chars - _loc2_.length)
      {
         _loc2_ = "0" + _loc2_;
         _loc1_ = _loc1_ + 1;
      }
      return _loc2_;
   }
   function TraceCells()
   {
      var _loc5_ = 0;
      var _loc3_;
      var _loc2_;
      var _loc4_;
      while(_loc5_ < this.cellRows)
      {
         _loc3_ = "";
         _loc2_ = 0;
         while(_loc2_ < this.cellCols)
         {
            _loc4_ = this.cells[_loc5_][_loc2_];
            _loc3_ = _loc3_.concat(_loc4_.cost);
            _loc2_ = _loc2_ + 1;
         }
         trace(_loc3_);
         _loc5_ = _loc5_ + 1;
      }
   }
   function StorePath(path, LR, force)
   {
      var _loc7_;
      var _loc6_;
      var _loc9_;
      var _loc8_;
      var _loc12_;
      var _loc2_;
      var _loc4_;
      var _loc3_ = path.length - 1;
      while(_loc3_ > 0)
      {
         _loc6_ = path[_loc3_][0];
         _loc7_ = path[_loc3_][1];
         _loc8_ = path[_loc3_ - 1][0];
         _loc9_ = path[_loc3_ - 1][1];
         _loc2_ = this.cells[_loc6_][_loc7_];
         _loc4_ = this.cells[_loc8_][_loc9_];
         _loc2_.pathID = this.pathID;
         if(LR)
         {
            if(_loc2_.nextCellLR == undefined)
            {
               _loc2_.nextCellLR = _loc4_;
               _loc4_.parentCellsLR.push(_loc2_);
            }
            else if(!force)
            {
               break;
            }
         }
         else if(_loc2_.nextCellUD == undefined)
         {
            _loc2_.nextCellUD = _loc4_;
            _loc4_.parentCellsUD.push(_loc2_);
         }
         else if(!force)
         {
            break;
         }
         _loc3_ = _loc3_ - 1;
      }
   }
   function AddKill(c)
   {
      var _loc3_ = this.bountyField.getNextHighestDepth();
      if(this.infoPanel.creep == c)
      {
         this.CancelSelect();
      }
      this.AdjustGold(c.bounty);
      this.AdjustScore(c.bounty);
      if(c.bounty > 0)
      {
         this.bountyField.attachMovie("Bounty","bounty" + _loc3_,_loc3_,{_x:c._x,_y:c._y - 10,num:c.bounty});
      }
      this.PlaySound("SPLAT.WAV");
      this.creepDied = true;
      this.creepKills++;
   }
   function LoseALife(c)
   {
      this.lives--;
      this.topMenu.lives.text = this.lives;
      if(this.infoPanel.creep == c)
      {
         this.CancelSelect();
      }
      this.PlaySound("YIPPEE.WAV");
      if(this.lives == 0)
      {
         this.ShowFinish();
      }
      this.creepDied = true;
   }
   function SendNextLevel()
   {
      if(this.gameState == 1)
      {
         this.NextLevel(true);
      }
      else if(this.gameState == 0)
      {
         this.Start();
      }
   }
   function NextLevel(early)
   {
      if(this.finished && this.creeps.length == 0)
      {
         this.ShowFinish();
         return undefined;
      }
      if(early && !this.infChal)
      {
         this.levelBonus += this.timeToLevel * 2;
         this.AdjustScore(0);
      }
      if(this.speedChal)
      {
         this.currentLevelTime = 15;
         this.timeToLevel = this.currentLevelTime;
      }
      else
      {
         this.currentLevelTime = this.levelTime + int(this.level / 5);
         this.timeToLevel = this.currentLevelTime;
      }
      if(this.timeToLevel > 50)
      {
         this.timeToLevel = 50;
      }
      this.levelBar.SetLevel(this.level,this.timeToLevel,!this.infChal ? this.level > 48 : this.level > 98);
      this.level++;
      this.currentWave = this.waves[this.level];
      this.topMenu.level.text = this.level;
      this.AddWave(this.currentWave);
      if(this.level == this.waves.length - 1)
      {
         this.btnNextLevel._visible = false;
         this.finished = true;
         this.topMenu.timeleft.text = "";
         this.timeToLevel = 0;
      }
   }
   function InitWaves()
   {
      var _loc5_;
      var _loc3_;
      var _loc15_;
      var _loc18_ = false;
      var _loc7_ = 0;
      var _loc6_ = 0;
      var _loc16_ = 0;
      var _loc2_;
      switch(this.difficulty)
      {
         case 1:
            _loc5_ = 1;
            _loc3_ = 20;
            _loc15_ = 2.2;
            break;
         case 2:
         case 5:
            _loc5_ = 1;
            _loc3_ = 20;
            _loc15_ = 2.2;
            break;
         case 3:
            _loc5_ = 1;
            _loc3_ = 30;
            _loc15_ = 2.2;
            break;
         case 4:
            _loc5_ = 1;
            _loc3_ = 30;
            _loc15_ = 2.1;
      }
      this.waves = new Array();
      this.waves[0] = 1;
      var _loc17_ = !this.infChal ? 50 : 100;
      var _loc4_ = 0;
      while(_loc4_ < _loc17_)
      {
         if(_loc4_ == 49)
         {
            _loc2_ = {count:30,bounty:_loc5_,size:100,health:int(_loc3_ / 1.3),speed:1,flying:false,immune:true,spawn:1,delay:30};
            if(this.difficulty == 2)
            {
               _loc2_.immune = false;
            }
            _loc2_.color = 11141290;
            _loc2_.level = _loc4_ + 1;
            this.waves.push(_loc2_);
         }
         else
         {
            _loc6_ = _loc6_ + 1;
            _loc7_ = _loc7_ + 1;
            if(this.onlySpawn)
            {
               _loc2_ = {count:4,bounty:_loc5_ * 2,size:130,health:_loc3_ * 3,speed:1,flying:false,immune:false,spawn:3,delay:20};
               if(_loc4_ < 20)
               {
                  _loc2_.spawn = 2;
               }
            }
            else
            {
               switch(_loc6_)
               {
                  case 1:
                     _loc2_ = {count:10,bounty:_loc5_,size:100,health:_loc3_,speed:1,flying:false,immune:false,spawn:1,delay:20};
                     break;
                  case 2:
                     _loc2_ = {count:10,bounty:_loc5_,size:100,health:_loc3_ * 1.33,speed:1,flying:false,spawn:1,delay:20};
                     break;
                  case 3:
                     _loc2_ = {count:10,bounty:_loc5_,size:110,health:_loc3_ * 1.5,speed:1,flying:false,immune:false,spawn:1,delay:1};
                     break;
                  case 4:
                     _loc2_ = {count:10,bounty:_loc5_,size:120,health:_loc3_ * 1.66,speed:1,flying:false,immune:true,spawn:1,delay:20};
                     break;
                  case 5:
                     _loc2_ = {count:10,bounty:_loc5_,size:110,health:_loc3_ * 1.8,speed:(!(this.difficulty < 3 && _loc4_ == 3) ? 1.5 : 1.25),flying:false,immune:false,spawn:1,delay:20};
                     break;
                  case 6:
                     _loc2_ = {count:4,bounty:int(_loc5_ * 2.5),size:130,health:_loc3_ * 3,speed:1,flying:false,immune:false,spawn:(this.difficulty >= 3 ? 3 : 2),delay:20};
                     break;
                  case 7:
                     _loc2_ = {count:10,bounty:_loc5_,size:120,health:_loc3_ * 2,speed:1,flying:true,immune:false,spawn:1,delay:20};
               }
            }
            _loc2_.level = _loc4_ + 1;
            if(this.difficulty == 1 && _loc4_ < 8)
            {
               _loc2_.flying = false;
               _loc2_.immune = false;
               _loc2_.speed = 1;
               _loc2_.delay = 25;
               _loc2_.spawn = 1;
               _loc2_.count = 10;
            }
            if(this.difficulty == 1)
            {
               _loc2_.bounty = int(_loc2_.bounty * 1.5);
               if(_loc2_.flying)
               {
                  _loc2_.health /= 2;
               }
               if(_loc2_.spawn > 1)
               {
                  _loc2_.spawn = 2;
               }
            }
            if(_loc4_ > 49)
            {
               _loc3_ *= 1.09;
               _loc2_.health = _loc3_;
            }
            if(_loc6_ == 7)
            {
               if(_loc4_ < 50)
               {
                  _loc3_ *= _loc15_;
               }
               _loc6_ = 0;
               _loc5_ += 1;
            }
            _loc2_.color = 2236962;
            if(_loc2_.immune)
            {
               _loc2_.color = 11141290;
            }
            if(_loc2_.flying)
            {
               _loc2_.color = 11184640;
            }
            if(_loc2_.speed > 1)
            {
               _loc2_.color = 11141120;
            }
            if(_loc2_.delay < 15)
            {
               _loc2_.color = 21930;
            }
            if(_loc2_.spawn > 1)
            {
               _loc2_.color = 21760;
               if(_loc4_ == 6)
               {
                  _loc2_.spawn = 2;
               }
            }
            if(_loc7_ == 8)
            {
               if(!this.onlySpawn)
               {
                  if(_loc2_.speed > 1.25)
                  {
                     _loc2_.speed = 1.25;
                  }
                  else
                  {
                     _loc2_.speed = 0.8;
                  }
                  if(_loc2_.delay < 15)
                  {
                     _loc2_.count = 3;
                     _loc2_.bounty = _loc5_ * 6;
                     _loc2_.health *= 5;
                     _loc2_.speed = 1;
                  }
                  else if(_loc2_.spawn == 1)
                  {
                     _loc2_.count = 1;
                     _loc2_.bounty = _loc5_ * 20;
                     _loc2_.health *= 12;
                  }
                  else
                  {
                     _loc2_.count = 1;
                     _loc2_.bounty = _loc5_ * 20;
                     _loc2_.health *= 3;
                  }
                  _loc2_.size = 150;
               }
               _loc7_ = 0;
            }
            _loc2_.health = int(_loc2_.health);
            _loc16_ += _loc2_.count * _loc2_.bounty;
            this.waves.push(_loc2_);
         }
         trace(_loc2_.level + " " + _loc2_.count + " " + _loc2_.health + " " + _loc2_.bounty);
         _loc4_ = _loc4_ + 1;
      }
      trace(_loc16_ * 2);
      this.cg = _loc16_ * 2;
   }
   function InitTowers()
   {
      this.towers = [];
      this.towers[1] = [];
      this.towers[1][1] = {level:1,towerName:"Pellet Tower",towerType:1,cost:"5",hitRate:48,range:60,damage:10,splash:0,slow:0,bash:0,rotating:true,desc:"Cheap tower that fires pellets."};
      this.towers[1][2] = {level:2,towerName:"Pellet Tower 2",towerType:1,cost:"10",hitRate:48,range:60,damage:20,splash:0,slow:0,bash:0,rotating:true,desc:"Adds more damage."};
      this.towers[1][3] = {level:3,towerName:"Pellet Tower 3",towerType:1,cost:"20",hitRate:48,range:60,damage:40,splash:0,slow:0,bash:0,rotating:true,desc:"Adds more damage."};
      this.towers[1][4] = {level:4,towerName:"Pellet Tower 4",towerType:1,cost:"40",hitRate:48,range:60,damage:80,splash:0,slow:0,bash:0,rotating:true,desc:"Adds more damage."};
      this.towers[1][5] = {level:5,towerName:"Pellet Tower 5",towerType:1,cost:"80",hitRate:48,range:60,damage:160,splash:0,slow:0,bash:0,rotating:true,desc:"Adds more damage."};
      this.towers[1][6] = {level:6,towerName:"Sniper Tower",towerType:1,cost:"200",hitRate:64,range:180,damage:400,splash:0,slow:0,bash:0,rotating:true,desc:"Turns into a sniper tower. Final upgrade."};
      this.towers[2] = [];
      this.towers[2][1] = {level:1,towerName:"Dart Tower",towerType:2,cost:"20",hitRate:72,range:90,damage:10,splash:35,slow:0,bash:0,rotating:true,desc:"Slow firing tower that damages an area on the ground."};
      this.towers[2][2] = {level:2,towerName:"Dart Tower 2",towerType:2,cost:"35",hitRate:72,range:100,damage:20,splash:40,slow:0,bash:0,rotating:true,desc:"Increases damage, splash and range."};
      this.towers[2][3] = {level:3,towerName:"Dart Tower 3",towerType:2,cost:"70",hitRate:72,range:110,damage:40,splash:45,slow:0,bash:0,rotating:true,desc:"Increases damage, splash and range."};
      this.towers[2][4] = {level:4,towerName:"Dart Tower 4",towerType:2,cost:"130",hitRate:72,range:120,damage:80,splash:55,slow:0,bash:0,rotating:true,desc:"Increases damage, splash and range."};
      this.towers[2][5] = {level:5,towerName:"Dart Tower 5",towerType:2,cost:"240",hitRate:72,range:130,damage:160,splash:60,slow:0,bash:0,rotating:true,desc:"Increases damage, splash and range."};
      this.towers[2][6] = {level:6,towerName:"ICBM Tower",towerType:2,cost:"400",hitRate:72,range:140,damage:300,splash:65,slow:0,bash:0,rotating:true,desc:"Increases damage, splash and range. Final upgrade."};
      this.towers[3] = [];
      this.towers[3][1] = {level:1,towerName:"Squirt Tower",towerType:3,cost:"15",hitRate:12,range:70,damage:5,splash:0,slow:0,bash:0,rotating:true,desc:"Quick firing tower that upgrades well."};
      this.towers[3][2] = {level:2,towerName:"Squirt Tower 2",towerType:3,cost:"27",hitRate:12,range:70,damage:10,splash:0,slow:0,bash:0,rotating:true,desc:"Increases damage by +90%."};
      this.towers[3][3] = {level:3,towerName:"Squirt Tower 3",towerType:3,cost:"50",hitRate:12,range:70,damage:18,splash:0,slow:0,bash:0,rotating:true,desc:"Increases damage by +90%."};
      this.towers[3][4] = {level:4,towerName:"Squirt Tower 4",towerType:3,cost:"85",hitRate:12,range:70,damage:34,splash:0,slow:0,bash:0,rotating:true,desc:"Increases damage by +90%."};
      this.towers[3][5] = {level:5,towerName:"Squirt Tower 5",towerType:3,cost:"160",hitRate:12,range:70,damage:65,splash:0,slow:0,bash:0,rotating:true,desc:"Increases damage by +90%."};
      this.towers[3][6] = {level:6,towerName:"Typhoon Tower",towerType:3,cost:"450",hitRate:8,range:90,damage:320,splash:0,slow:0,bash:0,rotating:true,desc:"Increases range and damage by +400%. Final upgrade."};
      this.towers[4] = [];
      this.towers[4][1] = {level:1,towerName:"Swarm Tower",towerType:4,cost:"50",hitRate:18,range:60,damage:20,splash:0,slow:0,bash:0,rotating:false,desc:"Anti-air tower that fires 4 missiles at a time."};
      this.towers[4][2] = {level:2,towerName:"Swarm Tower 2",towerType:4,cost:"80",hitRate:18,range:60,damage:40,splash:0,slow:0,bash:0,rotating:false,desc:"Increases damage."};
      this.towers[4][3] = {level:3,towerName:"Swarm Tower 3",towerType:4,cost:"130",hitRate:18,range:65,damage:80,splash:5,slow:0,bash:0,rotating:false,desc:"Increases damage, range and adds splash."};
      this.towers[4][4] = {level:4,towerName:"Swarm Tower 4",towerType:4,cost:"205",hitRate:18,range:65,damage:160,splash:10,slow:0,bash:0,rotating:false,desc:"Increases damage and splash."};
      this.towers[4][5] = {level:5,towerName:"Swarm Tower 5",towerType:4,cost:"330",hitRate:18,range:70,damage:320,splash:15,slow:0,bash:0,rotating:false,desc:"Increases damage, splash and range."};
      this.towers[4][6] = {level:6,towerName:"Storm Tower",towerType:4,cost:"640",hitRate:12,range:75,damage:480,splash:20,slow:0,bash:0,rotating:false,desc:"Increases damage, splash and range. Final upgrade."};
      this.towers[5] = [];
      this.towers[5][1] = {level:1,towerName:"Frost Tower",towerType:5,cost:"50",hitRate:48,range:50,damage:10,splash:35,slow:15,bash:0,rotating:true,desc:"This tower freezes creeps to slow them down."};
      this.towers[5][2] = {level:2,towerName:"Frost Tower 2",towerType:5,cost:"75",hitRate:48,range:50,damage:15,splash:35,slow:20,bash:0,rotating:true,desc:"Increases splash and slow."};
      this.towers[5][3] = {level:3,towerName:"Frost Tower 3",towerType:5,cost:"100",hitRate:48,range:50,damage:20,splash:40,slow:25,bash:0,rotating:true,desc:"Increases splash and slow."};
      this.towers[5][4] = {level:4,towerName:"Frost Tower 4",towerType:5,cost:"125",hitRate:48,range:50,damage:25,splash:45,slow:30,bash:0,rotating:true,desc:"Increases splash and slow."};
      this.towers[5][5] = {level:5,towerName:"Frost Tower 5",towerType:5,cost:"150",hitRate:48,range:50,damage:30,splash:50,slow:35,bash:0,rotating:true,desc:"Increases splash and slow."};
      this.towers[5][6] = {level:6,towerName:"Blizzard Tower",towerType:5,cost:"200",hitRate:48,range:75,damage:40,splash:50,slow:40,bash:0,rotating:true,desc:"Increases splash, slow and range. Final upgrade."};
      this.towers[6] = [];
      this.towers[6][1] = {level:1,towerName:"Bash Tower",towerType:6,cost:"30",hitRate:52,range:40,damage:15,splash:40,slow:0,bash:4,rotating:false,desc:"Damages the ground around it, plus a chance to stun."};
      this.towers[6][2] = {level:2,towerName:"Bash Tower 2",towerType:6,cost:"55",hitRate:52,range:40,damage:27,splash:40,slow:0,bash:7,rotating:false,desc:"7% stun, increases damage."};
      this.towers[6][3] = {level:3,towerName:"Bash Tower 3",towerType:6,cost:"90",hitRate:52,range:40,damage:50,splash:40,slow:0,bash:10,rotating:false,desc:"10% stun, increases damage."};
      this.towers[6][4] = {level:4,towerName:"Bash Tower 4",towerType:6,cost:"160",hitRate:52,range:40,damage:90,splash:45,slow:0,bash:13,rotating:false,desc:"13% stun, increases damage."};
      this.towers[6][5] = {level:5,towerName:"Bash Tower 5",towerType:6,cost:"280",hitRate:48,range:45,damage:160,splash:45,slow:0,bash:15,rotating:false,desc:"15% stun, increases damage."};
      this.towers[6][6] = {level:6,towerName:"Quake Tower",towerType:6,cost:"490",hitRate:40,range:55,damage:285,splash:55,slow:0,bash:17,rotating:false,desc:"17% stun, increases damage. Final upgrade."};
   }
   function FilterCreeps()
   {
      var _loc2_ = 0;
      while(_loc2_ < this.creeps.length)
      {
         if("" + this.creeps[_loc2_] == "")
         {
            this.creeps.splice(_loc2_,1);
         }
         else
         {
            _loc2_ = _loc2_ + 1;
         }
      }
   }
   function AddSpawnCreeps(cr)
   {
      if(cr.spawnLevel == cr.spawnMax)
      {
         return undefined;
      }
      var _loc5_ = this.creepField.getNextHighestDepth();
      var _loc14_ = cr.LR;
      var _loc29_ = 2;
      var _loc6_ = this.cells[int((cr.nextY - this.startY) / this.gridSize)][int((cr.nextX - this.startX) / this.gridSize)];
      var _loc9_ = int(cr.startHealth / _loc29_);
      var _loc7_ = [];
      var _loc8_ = _loc6_.row - 2;
      var _loc4_;
      var _loc3_;
      while(_loc8_ < _loc6_.row + 3)
      {
         _loc4_ = _loc6_.col - 2;
         while(_loc4_ < _loc6_.col + 3)
         {
            _loc3_ = this.cells[_loc8_][_loc4_];
            if(_loc14_)
            {
               if(_loc3_.moveCostLR > 0)
               {
                  _loc7_.push(_loc3_);
               }
            }
            else if(_loc3_.moveCostUD > 0)
            {
               _loc7_.push(_loc3_);
            }
            _loc4_ = _loc4_ + 1;
         }
         _loc8_ = _loc8_ + 1;
      }
      var _loc12_ = 0;
      var _loc11_;
      var _loc10_;
      while(_loc12_ < _loc29_)
      {
         _loc11_ = _loc7_[int(Math.random() * _loc7_.length)];
         _loc10_ = cr.endCell;
         if(_loc14_)
         {
            this.creeps.push(this.creepField.attachMovie("Creep","creep" + _loc5_,_loc5_,{id:_loc5_,spawnMax:cr.spawnMax,spawnLevel:cr.spawnLevel + 1,startDelay:0,startCell:_loc11_,endCell:_loc10_,bounty:0,size:cr.size - 10,health:_loc9_,shotHealth:_loc9_,speed:cr.speed,immune:cr.immune,flying:cr.flying,color:cr.color,level:cr.level,LR:true}));
            _loc5_ = _loc5_ + 1;
         }
         else
         {
            this.creeps.push(this.creepField.attachMovie("Creep","creep" + _loc5_,_loc5_,{id:_loc5_,spawnMax:cr.spawnMax,spawnLevel:cr.spawnLevel + 1,startDelay:0,startCell:_loc11_,endCell:_loc10_,bounty:0,size:cr.size - 10,health:_loc9_,shotHealth:_loc9_,speed:cr.speed,immune:cr.immune,flying:cr.flying,color:cr.color,level:cr.level,LR:false}));
            _loc5_ = _loc5_ + 1;
         }
         this.creeps[this.creeps.length - 1].DoExplode(cr._x,cr._y);
         _loc12_ = _loc12_ + 1;
      }
   }
   function AddWave(lvl)
   {
      var _loc3_ = this.creepField.getNextHighestDepth();
      this.creepCountLR = lvl.count;
      if(this.difficulty > 1)
      {
         this.creepCountUD = lvl.count;
      }
      else
      {
         this.creepCountUD = 0;
      }
      _loc3_ = _loc3_ + this.creepCountLR + this.creepCountUD;
      this.FilterCreeps();
      var _loc4_ = 0;
      var _loc6_;
      var _loc5_;
      var _loc7_;
      var _loc8_;
      while(_loc4_ < lvl.count)
      {
         _loc7_ = this.openingStartRow + int(Math.random() * (this.openingEndRow - this.openingStartRow + 1));
         _loc6_ = this.cells[_loc7_][0];
         _loc5_ = this.cells[_loc7_][this.cellCols - 1];
         this.creeps.push(this.creepField.attachMovie("Creep","creep" + _loc3_,_loc3_,{id:this.creepCount,startDelay:_loc4_ * lvl.delay,startCell:_loc6_,endCell:_loc5_,bounty:lvl.bounty,size:lvl.size,health:lvl.health,shotHealth:lvl.health,speed:lvl.speed,immune:lvl.immune,flying:lvl.flying,color:lvl.color,level:lvl.level,spawnMax:lvl.spawn,spawnLevel:1,LR:true}));
         _loc3_ = _loc3_ - 1;
         this.creepCount++;
         if(this.difficulty > 1)
         {
            _loc8_ = this.openingStartCol + int(Math.random() * (this.openingEndCol - this.openingStartCol + 1));
            _loc6_ = this.cells[0][_loc8_];
            _loc5_ = this.cells[this.cellRows - 1][_loc8_];
            this.creeps.push(this.creepField.attachMovie("Creep","creep" + _loc3_,_loc3_,{id:this.creepCount,startDelay:_loc4_ * lvl.delay,startCell:_loc6_,endCell:_loc5_,bounty:lvl.bounty,size:lvl.size,health:lvl.health,shotHealth:lvl.health,speed:lvl.speed,immune:lvl.immune,flying:lvl.flying,color:lvl.color,level:lvl.level,spawnMax:lvl.spawn,spawnLevel:1,LR:false}));
            _loc3_ = _loc3_ - 1;
            this.creepCount++;
         }
         _loc4_ = _loc4_ + 1;
      }
      this.newLevelTick = lvl.count >= 3 ? 5 : 2;
   }
   function InitMap()
   {
      this.CreateCellArray();
   }
   function SetMap(numAcross, numHigh, posX, posY, gridPixels, openingSR, openingER, openingSC, openingEC)
   {
      this.startX = posX;
      this.endX = this.startX + numAcross * gridPixels;
      this.startY = posY;
      this.endY = this.startY + numHigh * gridPixels;
      this.gridSize = gridPixels;
      this.cellCols = numAcross;
      this.cellRows = numHigh;
      this.openingStartRow = openingSR;
      this.openingStartCol = openingSC;
      this.openingEndRow = openingER;
      this.openingEndCol = openingEC;
      this.midRow = int(this.cellRows / 2);
      this.midCol = int(this.cellCols / 2);
      this.gridField.Init();
   }
   function CreateCellArray()
   {
      this.cells = new Array(this.cellRows - 1);
      var _loc4_ = 0;
      var _loc2_;
      var _loc3_;
      while(_loc4_ < this.cellRows)
      {
         this.cells[_loc4_] = new Array(this.cellCols - 1);
         _loc2_ = 0;
         while(_loc2_ < this.cellCols)
         {
            _loc3_ = new Cell();
            _loc3_.row = _loc4_;
            _loc3_.col = _loc2_;
            _loc3_.top = _loc4_ * this.gridSize + this.startY;
            _loc3_.left = _loc2_ * this.gridSize + this.startX;
            if(_loc4_ == 0 || _loc4_ == this.cellRows - 1 || _loc2_ == 0 || _loc2_ == this.cellCols - 1)
            {
               _loc3_.cost = 0;
               _loc3_.barrier = true;
            }
            else
            {
               _loc3_.cost = 1;
            }
            this.cells[_loc4_][_loc2_] = _loc3_;
            _loc2_ = _loc2_ + 1;
         }
         _loc4_ = _loc4_ + 1;
      }
      this.endCellsLR = [];
      this.endCellsUD = [];
      _loc4_ = this.openingStartRow;
      while(_loc4_ <= this.openingEndRow)
      {
         this.cells[_loc4_][0].cost = 1;
         this.cells[_loc4_][this.cellCols - 1].cost = 1;
         this.endCellsLR.push(this.cells[_loc4_][this.cellCols - 1]);
         _loc4_ = _loc4_ + 1;
      }
      if(this.difficulty > 1)
      {
         _loc4_ = this.openingStartCol;
         while(_loc4_ <= this.openingEndCol)
         {
            this.cells[0][_loc4_].cost = 1;
            this.cells[this.cellRows - 1][_loc4_].cost = 1;
            this.endCellsUD.push(this.cells[this.cellRows - 1][_loc4_]);
            _loc4_ = _loc4_ + 1;
         }
      }
      this.startCellLR = this.cells[this.midRow][0];
      this.endCellLR = this.cells[this.midRow][this.cellCols - 1];
      this.startCellUD = this.cells[0][this.midCol];
      this.endCellUD = this.cells[this.cellRows - 1][this.midCol];
      var _loc6_;
      var _loc5_;
      loop10:
      switch(this.mapMode)
      {
         case 1:
            _loc4_ = 2;
            while(_loc4_ < this.cellRows - 2)
            {
               this.cells[_loc4_][this.midCol].cost = 0;
               this.cells[_loc4_][this.midCol].barrier = true;
               this.cells[_loc4_][this.midCol - 1].cost = 0;
               this.cells[_loc4_][this.midCol - 1].barrier = true;
               _loc4_ = _loc4_ + 1;
            }
            _loc4_ = 2;
            while(true)
            {
               if(_loc4_ >= this.cellCols - 2)
               {
                  break loop10;
               }
               this.cells[this.midRow][_loc4_].cost = 0;
               this.cells[this.midRow][_loc4_].barrier = true;
               this.cells[this.midRow - 1][_loc4_].cost = 0;
               this.cells[this.midRow - 1][_loc4_].barrier = true;
               _loc4_ = _loc4_ + 1;
            }
            break;
         case 2:
            _loc6_ = 3;
            while(true)
            {
               if(_loc6_ >= this.cellCols - 5)
               {
                  break loop10;
               }
               _loc5_ = 4;
               while(_loc5_ < this.cellCols)
               {
                  _loc4_ = 0;
                  while(_loc4_ < 3)
                  {
                     _loc2_ = 0;
                     while(_loc2_ < 4)
                     {
                        this.cells[_loc6_ + _loc4_][_loc5_ + _loc2_].barrier = true;
                        this.cells[_loc6_ + _loc4_][_loc5_ + _loc2_].cost = 0;
                        _loc2_ = _loc2_ + 1;
                     }
                     _loc4_ = _loc4_ + 1;
                  }
                  _loc5_ += 8;
               }
               _loc6_ += 5;
            }
            break;
         case 0:
      }
      this.gridField.DrawGrid();
   }
   function ClearTowers()
   {
      var _loc3_;
      var _loc4_ = 0;
      var _loc2_;
      while(_loc4_ < this.cellRows)
      {
         _loc2_ = 0;
         while(_loc2_ < this.cellCols)
         {
            _loc3_ = this.cells[_loc4_][_loc2_];
            if(_loc3_.tower)
            {
               removeMovieClip(_loc3_.tower);
            }
            _loc3_.rangeTowers = [];
            _loc2_ = _loc2_ + 1;
         }
         _loc4_ = _loc4_ + 1;
      }
   }
   function ClearCreeps()
   {
      var _loc2_ = 0;
      while(_loc2_ < this.creepField.getNextHighestDepth())
      {
         removeMovieClip(this.creepField["creep" + _loc2_]);
         _loc2_ = _loc2_ + 1;
      }
      this.creeps = [];
   }
   function ClearEffects()
   {
      var _loc2_ = 0;
      while(_loc2_ < this.effectsField.getNextHighestDepth())
      {
         removeMovieClip(this.effectsField["bounty" + _loc2_]);
         removeMovieClip(this.effectsField["fragment" + _loc2_]);
         _loc2_ = _loc2_ + 1;
      }
   }
   function ClearShots()
   {
      var _loc2_ = 0;
      while(_loc2_ < this.shotField.getNextHighestDepth())
      {
         removeMovieClip(this.shotField["shot" + _loc2_]);
         _loc2_ = _loc2_ + 1;
      }
      _loc2_ = 0;
      while(_loc2_ < this.groundField.getNextHighestDepth())
      {
         removeMovieClip(this.groundField["shot" + _loc2_]);
         _loc2_ = _loc2_ + 1;
      }
   }
   function Chk()
   {
      var _loc2_ = new LocalConnection();
      var _loc1_ = _loc2_.domain();
      if(_loc1_.indexOf("handdrawngames.com",0) > 0)
      {
         return true;
      }
      return false;
   }
}
