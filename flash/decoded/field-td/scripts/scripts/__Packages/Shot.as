class Shot extends MovieClip
{
   var bash;
   var bashed;
   var creeps;
   var damage;
   var hitAir;
   var hitGround;
   var lastX;
   var lastY;
   var shotType;
   var slow;
   var splash;
   var target;
   var tick;
   var speed = 4;
   var accel = 0;
   function Shot()
   {
      super();
      this.gotoAndStop(this.shotType); //unpopped
      this.pointAtTarget();
      this._visible = false;
      var _loc0_;
      switch(this.shotType)
      {
         case 1:
            this.tick = 2;
            this.speed = 5;
            break;
         case 2:
            this.tick = 2;
            this.speed = 1;
            this.accel = 0.1;
            break;
         case 3:
            this.tick = 4;
            break;
         case 4:
            this.speed = 1;
            this.accel = 0.2;
            this.tick = 1;
            this._yscale = _loc0_ = 50;
            this._xscale = _loc0_;
            break;
         case 5:
            this.tick = 1;
            break;
         case 6:
            this._alpha = 60;
            this._yscale = _loc0_ = this.splash / 35 * 100;
            this._xscale = _loc0_;
            this.tick = 1;
            this.bashed = false;
         default:
            return;
      }
   }
   function LaserTarget()
   {
      this.lineStyle(1,0,100);
      this.moveTo(0,0);
      this.lineTo(this.target._x - this._x,this.target._y - this._y);
      this._visible = true;
      _root.game.AddExplosion(this.shotType,this.target._x,this.target._y,this.target.dx,this.target.dy);
   }
   function pointAtTarget()
   {
      var _loc3_;
      var _loc2_;
      switch(this.shotType)
      {
         case 2:
         case 4:
            _loc3_ = this.lastX - this._x;
            _loc2_ = this.lastY - this._y;
            this._rotation = Math.round(Math.atan2(_loc2_,_loc3_) * 180 / 3.141592653589793);
            break;
         case 3:
            this._rotation += 40;
            break;
         case 5:
            this._rotation += 20;
         case 1:
         default:
            return;
      }
   }
   function BashTargets()
   {
      var _loc4_;
      var _loc3_ = 0;
      var _loc2_;
      while(_loc3_ < this.creeps.length)
      {
         _loc2_ = this.creeps[_loc3_];
         if(_loc2_)
         {
            if(!_loc2_.flying)
            {
               if(this.InRange(_loc2_))
               {
                  _loc2_.shotHealth -= this.damage;
                  _loc2_.health -= this.damage;
                  if(this.bash > 0)
                  {
                     if(this.bash > Math.random() * 100)
                     {
                        _loc2_.SetBash(64);
                     }
                  }
               }
            }
         }
         _loc3_ = _loc3_ + 1;
      }
      this.bashed = true;
   }
   function onEnterFrame()
   {
      if(_root.game.gameState != 1)
      {
         return undefined;
      }
      if("" + this.target == "")
      {
         this.target = undefined;
      }
      if(--this.tick == 0)
      {
         this._visible = true;
      }
      var _loc7_;
      var _loc6_;
      var _loc9_;
      var _loc8_;
      var _loc4_;
      var _loc5_;
      var _loc3_;
      if(this.shotType == 6)
      {
         if(!this.bashed)
         {
            this.BashTargets();
         }
         if(this.tick < -12)
         {
            this.removeMovieClip();
         }
         else
         {
            this._alpha -= 5;
         }
      }
      else
      {
         if(this.target)
         {
            this.lastX = this.target._x;
            this.lastY = this.target._y;
            this.pointAtTarget();
         }
         if(this.accel > 0)
         {
            this.speed += this.accel;
         }
         _loc7_ = this.lastX - this._x;
         _loc6_ = this.lastY - this._y;
         _loc9_ = Math.sqrt(_loc7_ * _loc7_ + _loc6_ * _loc6_);
         _loc8_ = this.speed / _loc9_;
         this._x += _loc7_ * _loc8_;
         this._y += _loc6_ * _loc8_;
         if(Math.abs(_loc7_) < this.speed && Math.abs(_loc6_) < this.speed)
         {
            if(this.target)
            {
               _root.game.AddExplosion(this.shotType,this._x,this._y,this.target.dx,this.target.dy);
            }
            else
            {
               _root.game.AddExplosion(this.shotType,this._x,this._y,0,0);
            }
            if(this.splash == 0)
            {
               if(this.target)
               {
                  this.target.health -= this.damage;
                  if(this.slow > 0 && !this.target.immune)
                  {
                     this.target.SetSlow(this.slow,100);
                  }
               }
            }
            else
            {
               _loc5_ = 0;
               while(_loc5_ < this.creeps.length)
               {
                  _loc3_ = this.creeps[_loc5_];
                  if(_loc3_)
                  {
                     if(_loc3_.flying)
                     {
                        _loc4_ = this.hitAir;
                     }
                     else
                     {
                        _loc4_ = this.hitGround;
                     }
                     if(_loc4_)
                     {
                        _loc4_ = !_loc3_.immune ? true : !this.slow;
                     }
                     if(_loc4_)
                     {
                        if(this.InRange(_loc3_))
                        {
                           if(_loc3_ != this.target)
                           {
                              _loc3_.shotHealth -= this.damage;
                              _loc3_.health -= this.damage;
                           }
                           else
                           {
                              _loc3_.health -= this.damage;
                           }
                           if(this.slow > 0)
                           {
                              _loc3_.SetSlow(this.slow,100);
                           }
                        }
                     }
                  }
                  _loc5_ = _loc5_ + 1;
               }
            }
            this.removeMovieClip();
         }
      }
   }
   function InRange(c)
   {
      var _loc3_ = this._x - c._x;
      var _loc2_ = this._y - c._y;
      var _loc4_ = Math.sqrt(_loc3_ * _loc3_ + _loc2_ * _loc2_);
      if(_loc4_ <= this.splash)
      {
         return true;
      }
      return false;
   }
}
