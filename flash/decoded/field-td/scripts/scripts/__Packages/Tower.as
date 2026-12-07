class Tower extends MovieClip
{
   var bash;
   var chassis;
   var cost;
   var creeps;
   var damage;
   var dragged;
   var groundField;
   var hTower;
   var hitRate;
   var level;
   var pips;
   var range;
   var rotating;
   var scanTick;
   var selectFade;
   var selectNum;
   var shotField;
   var shotTick;
   var size;
   var slow;
   var splash;
   var target;
   var targetAngle;
   var targetNum;
   var targetTick;
   var targets;
   var topLeftCell;
   var towerName;
   var towerType;
   var upObject;
   var upTickTotal;
   var upTicks;
   var upgradeBar;
   function Tower()
   {
      super();
      this.shotField = _root.shotField;
      this.groundField = _root.groundField;
      this.hTower = _root.game.gridField.hTower;
      this._visible = false;
      this._width = this._height = _root.game.gridSize * this.size;
      this.upgradeBar._visible = false;
      this.gotoAndStop(this.towerType);
      this.shotTick = 0;
      this.size = 2;
      this.targetAngle = 0;
      this.targetTick = 0;
      this.scanTick = 6;
      this.upTicks = 0;
      this.upTickTotal = 0;
      this.targets = [];
      this.targetNum = -1;
      this.SetSelected(false);
   }
   function Upgrade(obj)
   {
      this.upObject = obj;
      this.upTickTotal = (2 + (this.level - 1) * 4) * 24;
      this.upTicks = this.upTickTotal;
      this.upgradeBar._visible = true;
      this.upgradeBar._width = 0;
      this.chassis._visible = false;
   }
   function ApplyUpgrade()
   {
      var _loc3_ = this.upObject.range != this.range;
      if(_loc3_)
      {
         _root.game.ModifyTowerRangeBox(this,false);
      }
      this.towerName = this.upObject.towerName;
      this.damage = this.upObject.damage;
      this.range = this.upObject.range;
      this.hitRate = this.upObject.hitRate;
      this.splash = this.upObject.splash;
      this.slow = this.upObject.slow;
      this.cost = this.upObject.cost;
      this.level = this.upObject.level;
      this.bash = this.upObject.bash;
      if(_loc3_)
      {
         _root.game.ModifyTowerRangeBox(this,true);
      }
      this.pips.SetPips(this.level - 1);
      this.SetRotation();
      this.upObject = undefined;
      this.upTicks = 0;
      this.upTickTotal = 0;
      this.upgradeBar._visible = false;
      this.chassis._visible = true;
   }
   function SetRotation()
   {
      if(this.rotating)
      {
         this.targetAngle = Math.random() * 360;
         this.chassis.turret._rotation = this.targetAngle;
      }
   }
   function SetSelected(tf)
   {
      this.hTower._visible = tf;
      select = tf;
      if(tf)
      {
         this.hTower._x = this.topLeftCell.left + 1;
         this.hTower._y = this.topLeftCell.top + 1;
         this.selectFade = 1;
         this.selectNum = 50;
         this.filters = [new flash.filters.GlowFilter(16750848,0.5,10,10,3,3)];
      }
      else
      {
         this.selectFade = 0;
         this.filters = [];
      }
   }
   function FadeSelect()
   {
      this.selectNum += this.selectFade * 5;
      if(this.selectFade == 1)
      {
         if(this.selectNum >= 50)
         {
            this.selectFade = -1;
         }
      }
      else if(this.selectNum <= 0)
      {
         this.selectFade = 1;
      }
      this.hTower._alpha = this.selectNum;
   }
   function TargetValid(c)
   {
      if(c)
      {
         if(c.flying)
         {
            if(this.towerType == 4)
            {
               ok = !c.forcedFly;
            }
            else
            {
               ok = this.towerType != 2 && this.towerType != 6;
            }
         }
         else if(c.immune)
         {
            ok = this.towerType != 4 && this.towerType != 5;
         }
         else
         {
            ok = this.towerType != 4;
         }
         if(ok)
         {
            ok = c.shotHealth > 0;
         }
      }
      return ok;
   }
   function AcquireTarget(num)
   {
      var _loc7_ = [];
      var _loc3_;
      var _loc6_ = 0;
      var _loc5_ = this.creeps.length;
      var _loc4_ = this.targetNum;
      this.targetTick = 0;
      var _loc2_;
      while(_loc6_ < _loc5_)
      {
         _loc6_ = _loc6_ + 1;
         if((_loc4_ = _loc4_ + 1) > _loc5_)
         {
            _loc4_ = 0;
         }
         _loc2_ = this.creeps[_loc4_];
         _loc3_ = false;
         if(_loc2_)
         {
            if(_loc2_.flying)
            {
               if(this.towerType == 4)
               {
                  _loc3_ = !_loc2_.forcedFly;
               }
               else
               {
                  _loc3_ = this.towerType != 2;
               }
            }
            else if(_loc2_.immune)
            {
               _loc3_ = this.towerType != 5 && this.towerType != 4;
            }
            else
            {
               _loc3_ = this.towerType != 4;
            }
            if(_loc3_)
            {
               if(_loc2_.shotHealth > 0 && this.InRange(_loc2_))
               {
                  if(_loc7_.push(_loc2_) == num)
                  {
                     break;
                  }
               }
            }
         }
      }
      if(_loc7_.length > 0)
      {
         this.targetNum = _loc7_[0].id;
      }
      else
      {
         this.targetNum = -1;
      }
      return _loc7_;
   }
   function onEnterFrame()
   {
      if(this.dragged)
      {
         return undefined;
      }
      if(this.selectFade != 0)
      {
         this.FadeSelect();
      }
      if(_root.game.gameState != 1)
      {
         return undefined;
      }
      if(this.upTicks > 0)
      {
         if(--this.upTicks == 0)
         {
            this.ApplyUpgrade();
         }
         else
         {
            this.upgradeBar._width = (1 - this.upTicks / this.upTickTotal) * 20;
         }
         return undefined;
      }
      this.shotTick--;
      var _loc3_;
      var _loc4_;
      if(this.towerType == 4)
      {
         if(_root.game.flyingCreeps)
         {
            if(this.shotTick < 0)
            {
               _loc3_ = 0;
               while(_loc3_ < this.targets.length)
               {
                  if(!this.InRange(this.targets[_loc3_]))
                  {
                     this.targets.splice(_loc3_,1);
                  }
                  else
                  {
                     _loc3_ = _loc3_ + 1;
                  }
               }
               if(this.targets.length < 4)
               {
                  this.targets = this.targets.concat(this.AcquireTarget(4 - this.targets.length));
               }
               _loc4_ = [];
               _loc4_.push([this._x - 7,this._y]);
               _loc4_.push([this._x + 7,this._y]);
               _loc4_.push([this._x,this._y + 7]);
               _loc4_.push([this._x,this._y - 7]);
               _loc3_ = 0;
               while(_loc3_ < this.targets.length)
               {
                  this.Fire(this.targets[_loc3_],_loc4_[_loc3_][0],_loc4_[_loc3_][1],_loc3_ == 0);
                  _loc3_ = _loc3_ + 1;
               }
               this.shotTick = this.hitRate;
            }
         }
      }
      else
      {
         if("" + this.target == "")
         {
            this.target = undefined;
            this.targetTick = this.shotTick >= this.scanTick ? this.scanTick : this.shotTick;
         }
         this.targetTick--;
         if(this.target && this.shotTick < 0)
         {
            if(this.target.shotHealth > 0 && this.InRange(this.target))
            {
               this.shotTick = this.hitRate;
               this.Fire(this.target,this._x,this._y,true);
            }
            else
            {
               this.target = undefined;
               this.targetTick = this.scanTick;
            }
         }
      }
      var _loc6_;
      var _loc5_;
      var _loc7_;
      if(this.rotating)
      {
         if(this.target)
         {
            _loc6_ = this.target._x - this._x;
            _loc5_ = this.target._y - this._y;
            _loc7_ = Math.round(Math.atan2(_loc5_,_loc6_) * 180 / 3.141592653589793);
            this.targetAngle = _loc7_;
         }
         this.chassis.turret._rotation = this.targetAngle;
      }
   }
   function Fire(target, posX, posY, playsnd)
   {
      var _loc4_;
      if(this.towerType != 6)
      {
         _loc4_ = this.shotField.getNextHighestDepth();
         this.shotField.attachMovie("Shot","shot" + _loc4_,_loc4_,{creeps:this.creeps,_x:posX,_y:posY,target:target,damage:this.damage,splash:this.splash,shotType:this.towerType,slow:this.slow,bash:this.bash,hitAir:this.towerType != 2,hitGround:this.towerType != 4});
         target.shotHealth -= this.damage;
      }
      else
      {
         _loc4_ = this.groundField.getNextHighestDepth();
         this.groundField.attachMovie("Shot","shot" + _loc4_,_loc4_,{creeps:this.creeps,_x:posX,_y:posY,target:target,damage:this.damage,splash:this.splash,shotType:this.towerType,slow:this.slow,bash:this.bash,hitAir:this.towerType != 2,hitGround:this.towerType != 4});
      }
      var _loc3_;
      if(playsnd)
      {
         switch(this.towerType)
         {
            case 1:
               _loc3_ = "eep.wav";
               break;
            case 2:
               _loc3_ = "kow.wav";
               break;
            case 3:
               _loc3_ = "pop.wav";
               break;
            case 4:
               _loc3_ = "zip.wav";
               break;
            case 5:
               _loc3_ = "frost.wav";
               break;
            case 6:
               _loc3_ = "THUD.WAV";
         }
         _root.game.PlaySound(_loc3_);
      }
   }
   function InRange(c)
   {
      var _loc3_ = this._x - c._x;
      var _loc2_ = this._y - c._y;
      var _loc4_ = Math.sqrt(_loc3_ * _loc3_ + _loc2_ * _loc2_);
      if(_loc4_ < this.range)
      {
         return true;
      }
      return false;
   }
}
