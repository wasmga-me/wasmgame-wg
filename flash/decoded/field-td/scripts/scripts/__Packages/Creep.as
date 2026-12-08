class Creep extends MovieClip
{
   var LR;
   var angle;
   var bashTicks;
   var bashed;
   var cCell;
   var color;
   var creep;
   var dead;
   var dx;
   var dy;
   var endCell;
   var entering;
   var flying;
   var forcedFly;
   var gridSize;
   var hCreepSlow;
   var health;
   var healthBar;
   var jitterX;
   var jitterY;
   var lastHealth;
   var nextX;
   var nextY;
   var nowX;
   var nowY;
   var offSet;
   var onEnterFrame;
   var size;
   var slowRatio;
   var slowTicks;
   var spawnLevel;
   var spawnMax;
   var speed;
   var startCell;
   var startDelay;
   var startHealth;
   function Creep()
   {
      super();
      this.gridSize = _root.game.gridSize;
      this.offSet = this.gridSize / 2;
      this.startHealth = this.health;
      this.lastHealth = this.startHealth;
      this.hCreepSlow._visible = false;
      this.dead = false;
      this.entering = true;
      this.forcedFly = false;
      this.slowRatio = 1;
      this.bashed = false;
      var _loc4_ = 1;
      if(this.flying)
      {
         _loc4_ = 2;
      }
      if(this.speed > 1)
      {
         _loc4_ = 3;
      }
      if(this.spawnMax > 1 && this.spawnLevel == 1)
      {
         _loc4_ = 4;
      }
      this.creep.gotoAndStop(_loc4_);
      this.hCreepSlow.gotoAndStop(_loc4_);
      this._visible = false;
      this.onEnterFrame = this.FrameTick;
   }
   function Init()
   {
      this.jitterX = int(Math.random() * this.gridSize / 2 - this.gridSize / 4);
      this.jitterY = int(Math.random() * this.gridSize / 2 - this.gridSize / 4);
      this.creep._xscale = this.size;
      this.creep._yscale = this.size;
      this.hCreepSlow._xscale = this.size;
      this.hCreepSlow._yscale = this.size;
      var _loc2_ = this.HEXtoRGB(this.color);
      this.creep._color = this.SetTint(_loc2_.r,_loc2_.g,_loc2_.b,35);
      this.cacheAsBitmap = true;
   }
   function onPress()
   {
      _root.game.SelectCreep(this);
   }
   function SetTint(r, g, b, amount)
   {
      var _loc2_ = new Object();
      _loc2_.ra = _loc2_.ga = _loc2_.ba = 100 - amount;
      var _loc3_ = amount / 100;
      _loc2_.rb = r * _loc3_;
      _loc2_.gb = g * _loc3_;
      _loc2_.bb = b * _loc3_;
      var _loc4_ = new Color(this.creep);
      _loc4_.setTransform(_loc2_);
      return _loc4_;
   }
   function HEXtoRGB(hex)
   {
      var _loc1_ = !isNaN(hex) ? hex : parseInt(hex,16);
      var _loc4_ = _loc1_ >> 16;
      var _loc5_ = (_loc1_ ^ _loc4_ << 16) >> 8;
      var _loc3_ = _loc1_ ^ _loc4_ << 16 ^ _loc5_ << 8;
      return {r:_loc4_,g:_loc5_,b:_loc3_};
   }
   function SetSlow(slow, time)
   {
      this.slowRatio = (100 - slow) / 100;
      this.slowTicks = time;
      this.hCreepSlow._visible = true;
   }
   function StopSlow()
   {
      this.hCreepSlow._visible = false;
      this.slowRatio = 1;
   }
   function SetBash(time)
   {
      this.bashTicks = time;
   }
   function StopBash()
   {
   }
   function DoExplode(posX, posY)
   {
      this._x = posX;
      this._y = posY;
      this.onEnterFrame = function()
      {
         var _loc3_;
         var _loc2_;
         if(!this._visible)
         {
            this._visible = true;
            this.Init();
            _loc3_ = this.startCell.left + this.offSet - this._x;
            _loc2_ = this.startCell.top + this.offSet - this._y;
            this.creep._rotation = Math.round(Math.atan2(_loc2_,_loc3_) * 180 / 3.141592653589793);
         }
         else
         {
            _loc3_ = this.startCell.left + this.offSet + this.jitterX - this._x;
            _loc2_ = this.startCell.top + this.offSet + this.jitterY - this._y;
            if(Math.abs(_loc3_) > 1 || Math.abs(_loc2_) > 1)
            {
               this._x += _loc3_ / 5;
               this._y += _loc2_ / 5;
            }
            else
            {
               this._x = int(this._x);
               this._y = int(this._y);
               this.onEnterFrame = this.FrameTick;
            }
         }
      };
   }
   function SetDirection(fromCell, toCell)
   {
      var _loc4_ = this.creep._rotation <= 0 ? -180 : 180;
      if(toCell.left == fromCell.left)
      {
         this.angle = toCell.top <= fromCell.top ? -90 : 90;
      }
      else if(toCell.top == fromCell.top)
      {
         this.angle = toCell.left <= fromCell.left ? _loc4_ : 0;
      }
      else
      {
         this.angle = toCell.left <= fromCell.left ? _loc4_ : 0;
         if(this.angle == 0)
         {
            this.angle = toCell.top <= fromCell.top ? -45 : 45;
         }
         else
         {
            this.angle = toCell.top <= fromCell.top ? -135 : 135;
         }
      }
   }
   function SetSpeed()
   {
      this.dx = 0;
      this.dy = 0;
      if(this.nextX == this.nowX)
      {
         this.dy = this.nextY <= this.nowY ? - this.speed : this.speed;
      }
      else if(this.nextY == this.nowY)
      {
         this.dx = this.nextX <= this.nowX ? - this.speed : this.speed;
      }
      else
      {
         this.dx = this.nextX <= this.nowX ? (- this.speed) / 1.4 : this.speed / 1.4;
         this.dy = this.nextY <= this.nowY ? (- this.speed) / 1.4 : this.speed / 1.4;
      }
   }
   function FrameTick()
   {
      var _loc5_;
      if(_root.game.gameState != 1)
      {
         return undefined;
      }
      var _loc3_;
      var _loc4_;
      var _loc6_;
      if(this.startDelay >= 0)
      {
         if(this.startDelay == 0)
         {
            this.Init();
         }
         this.startDelay--;
      }
      else
      {
         if(this.cCell == undefined)
         {
            this._visible = true;
            if(this.flying)
            {
               this.cCell = this.endCell;
               this.nextX = this.endCell.left + this.offSet;
               this.nextY = this.endCell.top + this.offSet;
               if(this.LR)
               {
                  this.nowX = -14;
                  this.nowY = this.nextY;
                  this.angle = 0;
               }
               else
               {
                  this.nowX = this.nextX;
                  this.nowY = -14;
                  this.angle = 90;
               }
            }
            else
            {
               this.cCell = this.startCell;
               this.cCell.creepCount++;
               this.nextX = this.cCell.left + this.offSet;
               this.nextY = this.cCell.top + this.offSet;
               if(this.spawnLevel < 2)
               {
                  if(this.LR)
                  {
                     this.nowX = -14;
                     this.nowY = this.nextY;
                     this.angle = 0;
                  }
                  else
                  {
                     this.nowX = this.nextX;
                     this.nowY = -14;
                     this.angle = 90;
                  }
               }
               else
               {
                  if(this.LR)
                  {
                     this.nowX = this.nextX - 1;
                     this.nowY = this.nextY;
                     this.angle = 0;
                  }
                  else
                  {
                     this.nowX = this.nextX;
                     this.nowY = this.nextY - 1;
                     this.angle = 90;
                  }
                  this.creep._rotation = int(this.creep._rotation / 15) * 15;
               }
            }
            this.SetSpeed();
            this.entering = false;
         }
         if(this.bashTicks > 0)
         {
            if(--this.bashTicks == 0)
            {
               this.StopBash();
               this._x = this.nowX + this.jitterX;
               this._y = this.nowY + this.jitterY;
            }
            else
            {
               this._x = this.nowX + this.jitterX + int(Math.random() * 2) - 1;
               this._y = this.nowY + this.jitterY + int(Math.random() * 2) - 1;
            }
         }
         else
         {
            if(this.slowTicks > 0)
            {
               if(--this.slowTicks == 0)
               {
                  this.StopSlow();
               }
            }
            this.nowX += this.dx * this.slowRatio;
            this.nowY += this.dy * this.slowRatio;
            _loc3_ = this.creep._rotation;
            if(this.angle != _loc3_)
            {
               if(this.angle > _loc3_)
               {
                  _loc3_ += 15;
                  this.creep._rotation = _loc3_;
                  this.hCreepSlow._rotation = _loc3_;
               }
               else if(this.angle < _loc3_)
               {
                  _loc3_ -= 15;
                  this.creep._rotation = _loc3_;
                  this.hCreepSlow._rotation = _loc3_;
               }
            }
            this._x = this.nowX + this.jitterX;
            this._y = this.nowY + this.jitterY;
            if(Math.abs(this.nowX - this.nextX) < this.speed && Math.abs(this.nowY - this.nextY) < this.speed)
            {
               if(this.dead)
               {
                  _root.game.LoseALife(this);
                  this.removeMovieClip();
                  return undefined;
               }
               if(this.LR)
               {
                  if(this.cCell.bestChildrenLR == undefined)
                  {
                     FloodPath.CreateBestChildren(_root.game.cells,this.cCell,this.LR);
                  }
                  if(this.cCell.bestChildrenLR.length)
                  {
                     _loc4_ = this.cCell.bestChildrenLR[int(Math.random() * this.cCell.bestChildrenLR.length)];
                  }
               }
               else
               {
                  if(this.cCell.bestChildrenUD == undefined)
                  {
                     FloodPath.CreateBestChildren(_root.game.cells,this.cCell,this.LR);
                  }
                  if(this.cCell.bestChildrenUD.length)
                  {
                     _loc4_ = this.cCell.bestChildrenUD[int(Math.random() * this.cCell.bestChildrenUD.length)];
                  }
               }
               this.cCell.creepCount--;
               if(_loc4_ != undefined)
               {
                  this.SetDirection(this.cCell,_loc4_);
                  _loc4_.creepCount++;
                  this.nextX = _loc4_.left + this.offSet;
                  this.nextY = _loc4_.top + this.offSet;
                  this.nowX = this.cCell.left + this.offSet;
                  this.nowY = this.cCell.top + this.offSet;
                  this.cCell = _loc4_;
                  this.SetSpeed();
               }
               else
               {
                  this.dead = true;
                  if(this.LR)
                  {
                     this.nextX += 48;
                     this.nextY = this.nowY;
                     this.angle = 0;
                  }
                  else
                  {
                     this.nextY += 48;
                     this.nextX = this.nowX;
                     this.angle = 90;
                  }
                  this.SetSpeed();
               }
            }
         }
         if(this.health <= 0)
         {
            _root.game.AddKill(this);
            if(this.spawnMax > 0)
            {
               _root.game.AddSpawnCreeps(this);
            }
            if(this.cCell)
            {
               this.cCell.creepCount--;
            }
            this.removeMovieClip();
         }
         else if(this.health != this.lastHealth)
         {
            this.healthBar._width = this.health / this.startHealth * 15;
            this.lastHealth = this.health;
         }
      }
   }
}
