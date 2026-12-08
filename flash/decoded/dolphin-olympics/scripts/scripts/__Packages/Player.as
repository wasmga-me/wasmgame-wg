class Player extends Observable
{
   var accelerating;
   var angle;
   var controller;
   var crash_angle;
   var crash_vx;
   var crash_vy;
   var direction;
   var exhausted;
   var flips;
   var hitFloor;
   var i;
   var jumping;
   var landing;
   var moving;
   var powerBoost;
   var restID;
   var resting;
   var slideDir;
   var slideRatio;
   var slideTime;
   var sliding;
   var slowingDown;
   var sparkID;
   var spinDegs;
   var stamina;
   var staminaBoost;
   var startHeight;
   var thisClip_mc;
   var thisGame;
   var turnRadius;
   var turnSpeed;
   var turningLeft;
   var turningRight;
   var ui;
   var upsideDown;
   var vBoost;
   var vx;
   var vy;
   var vz;
   var weight;
   static var staminaMax = 100;
   static var vMax = 13;
   static var power = 1.3;
   var slideHeight = 15;
   var maxTurn = 20;
   var slideReady = false;
   var kicked = false;
   var rolling = false;
   var sparkCount = 0;
   static var sparkMax = 10;
   var sparkSpeed = 10;
   static var sparkSpread = 40;
   var glowing = false;
   static var baseGlow = 2;
   var oldBoost = 0;
   var rollFrameCount = 0;
   var rollCount = 0;
   function Player(target_mc, g, xPos, yPos, pw, wgt, vx, vy)
   {
      super();
      var _loc3_ = target_mc.attachMovie("player","player_mc",target_mc.getNextHighestDepth());
      this.thisGame = g;
      this.ui = g.ui;
      this.addObserver(this.thisGame);
      _loc3_._x = xPos;
      _loc3_._y = yPos;
      this.powerBoost = 0;
      this.set_weight(wgt);
      this.set_stamina(100);
      this.staminaBoost = 0;
      this.set_vx(vx);
      this.set_vy(vy);
      this.vz = 0;
      this.set_crash_vx(0);
      this.set_crash_vy(0);
      this.thisClip_mc = _loc3_;
      this.set_angle(0);
      this.set_crash_angle(this.get_angle());
      this.turnRadius = 5;
      this.vBoost = 0;
      this.turnSpeed = this.thisGame.get_frameRate() * 1.5;
      this.flips = 0;
      this.accelerating = false;
      this.moving = false;
      this.turningLeft = false;
      this.turningRight = false;
      this.upsideDown = false;
      this.jumping = false;
      this.landing = false;
      this.hitFloor = false;
      this.direction = "right";
      this.exhausted = false;
      this.sliding = false;
      this.slideDir = "";
      setInterval(this,"checkUp",100);
      this.sparkID = setInterval(this,"sparkle",31);
   }
   function checkUp()
   {
      if(!Key.isDown(38))
      {
         clearInterval(this.controller.accelID);
         this.controller.accelID = null;
         if(!this.jumping && !this.exhausted)
         {
            this.rest();
         }
      }
   }
   function sparkle()
   {
      var _loc2_;
      var _loc5_;
      var _loc4_;
      var _loc3_;
      var _loc6_;
      if(this.vBoost > 0)
      {
         if(this.vBoost != this.oldBoost)
         {
            _loc2_ = new flash.filters.GlowFilter();
            _loc2_.blurX = baseGlow + this.vBoost * 1.1;
            _loc2_.blurY = baseGlow + this.vBoost * 1.1;
            _loc2_.alpha = 0.6 - 1.5 / this.vBoost;
            _loc2_.strength = 3 - 1 / this.vBoost;
            _loc2_.color = 16777215;
            this.thisClip_mc.filters = [_loc2_];
            this.glowing = true;
         }
         this.oldBoost = this.vBoost;
         this.sparkSpeed = 1 / this.vBoost;
         if(this.sparkCount >= this.sparkSpeed)
         {
            _loc5_ = this.thisGame.thisLevel.get_clip().sparkles_mc;
            _loc4_ = _loc5_.attachMovie("starburst","burst" + this.i,_loc5_.getNextHighestDepth());
            _loc3_ = new Object();
            _loc3_.x = Stage.width / 2 + Math.random() * sparkSpread + Math.random() * (- sparkSpread);
            _loc3_.y = Stage.height / 2 + Math.random() * sparkSpread + Math.random() * (- sparkSpread);
            _loc5_.globalToLocal(_loc3_);
            _loc4_._x = _loc3_.x;
            _loc4_._y = _loc3_.y;
            _loc4_.cacheAsBitmap = true;
            this.sparkCount = 0;
         }
         else
         {
            this.sparkCount += 0.1;
         }
      }
      else if(this.glowing)
      {
         if(this.thisClip_mc.filters[0].alpha > 0)
         {
            _loc6_ = this.thisClip_mc.filters[0];
            _loc6_.alpha -= 0.075;
            this.thisClip_mc.filters = [_loc6_];
         }
         else
         {
            this.glowing = false;
            this.thisClip_mc.filters = null;
         }
      }
   }
   function update_x()
   {
      var _loc2_ = this.get_clip();
      _loc2_._x += this.get_vx();
   }
   function update_y()
   {
      var _loc2_ = this.get_clip();
      _loc2_._y += this.get_vy();
   }
   function clearState()
   {
      this.accelerating = false;
      this.turningLeft = false;
      this.turningRight = false;
      this.moving = false;
      this.upsideDown = false;
      this.slowingDown = false;
      this.sliding = false;
   }
   function glide()
   {
      if(!this.moving & !this.rolling)
      {
         this.clearState();
         this.moving = true;
         this.thisClip_mc.dolphin_mc.gotoAndStop("moving");
      }
   }
   function startSlide(dir)
   {
      this.kicked = false;
      this.clearState();
      this.slideTime = 0;
      this.thisClip_mc.dolphin_mc.gotoAndPlay("tailslide");
      this.thisClip_mc._y -= this.slideHeight;
      this.startHeight = this.thisClip_mc._y;
      this.sliding = true;
      this.angle = 270;
      this.thisClip_mc._rotation = this.angle;
      this.slideDir = dir;
      this.set_vy(0);
      this.slideRatio = 90 / this.get_vx();
   }
   function slide()
   {
      var _loc2_;
      if(this.sliding)
      {
         this.slideTime++;
         if(this.slideDir == "right")
         {
            this.vx -= 0.2;
            if(this.vx < 2)
            {
               this.thisClip_mc.dolphin_mc.gotoAndStop("turningRight");
               this.angle = 180 + this.vx * this.slideRatio * 2;
               this.thisClip_mc._rotation = this.angle;
               if(this.angle > 270)
               {
                  _loc2_ = 360 - this.angle;
               }
               else
               {
                  _loc2_ = this.angle - 180;
               }
               _loc2_ /= 10;
               this.thisClip_mc._y = this.startHeight + _loc2_;
            }
            if(this.vx < 1)
            {
               this.endSlide();
            }
         }
         else if(this.slideDir == "left")
         {
            this.vx += 0.2;
            if(this.vx > -2)
            {
               this.thisClip_mc.dolphin_mc.gotoAndStop("turningLeft");
               this.angle = 360 - this.vx * this.slideRatio * 2;
               this.thisClip_mc._rotation = this.angle;
               if(this.angle > 270)
               {
                  _loc2_ = 360 - this.angle;
               }
               else
               {
                  _loc2_ = this.angle - 180;
               }
               _loc2_ /= 10;
               this.thisClip_mc._y = this.startHeight + _loc2_;
            }
            if(this.vx > -1)
            {
               this.endSlide();
            }
         }
      }
   }
   function endSlide()
   {
      this.sliding = false;
      this.set_crash_vz(0);
      this.slideReady = false;
      this.thisGame.endSlide();
   }
   function popSlide()
   {
      var _loc2_;
      if(!this.kicked)
      {
         this.kicked = true;
         this.thisClip_mc.gotoAndPlay("accelerating");
         this.set_vy(- Math.abs(this.get_vx()));
         _loc2_ = this.thisGame.toDegrees(Math.atan(this.get_vy() / this.get_vx()));
         if(this.slideDir == "right")
         {
            this.angle = 360 - Math.abs(_loc2_);
         }
         else
         {
            this.angle = 180 + Math.abs(_loc2_);
         }
         this.thisClip_mc._rotation = this.angle;
         this.endSlide();
      }
   }
   function roll()
   {
      this.clearState();
      if(!this.rolling)
      {
         this.rolling = true;
         this.thisClip_mc.dolphin_mc.gotoAndStop("rolling");
      }
      this.thisClip_mc.dolphin_mc.nextFrame();
      this.thisClip_mc.dolphin_mc.nextFrame();
      this.rollFrameCount += 2;
      if(this.jumping && this.rollFrameCount >= 14)
      {
         this.rollCount++;
         this.changed = true;
         this.notifyObservers("Barrel Roll");
         this.rollFrameCount = 0;
      }
   }
   function stopRoll()
   {
      this.rolling = false;
      this.rollFrameCount = 0;
      if(this.turningRight)
      {
         this.thisClip_mc.dolphin_mc.gotoAndStop("turningRight");
      }
      else if(this.turningLeft)
      {
         this.thisClip_mc.dolphin_mc.gotoAndStop("turningLeft");
      }
      else if(this.accelerating)
      {
         this.thisClip_mc.dolphin_mc.gotoAndPlay("accelerating");
      }
   }
   function accelerate()
   {
      if(!this.exhausted && !this.jumping)
      {
         clearInterval(this.restID);
         if(this.get_vz() < vMax + this.vBoost)
         {
            this.set_vz(this.get_vz() + power);
            this.changed = true;
            this.notifyObservers("stamina changed");
         }
         if(!this.accelerating && !this.turningLeft && !this.turningRight && !this.sliding)
         {
            this.clearState();
            this.accelerating = true;
            if(!this.rolling)
            {
               this.thisClip_mc.dolphin_mc.gotoAndPlay("accelerating");
            }
         }
      }
      else
      {
         this.changed = true;
         this.notifyObservers("exhausted");
         this.controller.disable();
         this.set_vz(0);
         this.set_vBoost(0);
         this.restID = setInterval(this,"rest",50);
      }
   }
   function rest()
   {
      if(this.stamina < staminaMax)
      {
         this.resting = true;
         this.stamina++;
      }
      else
      {
         clearInterval(this.restID);
         this.exhausted = false;
         this.thisGame.ui.get_clip().feedback_mc.exhausted_mc.gotoAndStop(1);
         this.controller.enable(this);
         this.resting = false;
      }
   }
   function set_restID(newID)
   {
      clearInterval(this.restID);
      this.restID = newID;
   }
   function get_restID()
   {
      return this.restID;
   }
   function slow_down()
   {
      this.roll();
      this.rest();
      this.clearState();
   }
   function eat()
   {
      this.vBoost += 2;
      this.ui.broadcast("Gulp!");
   }
   function turn_left()
   {
      var _loc2_ = this.get_vz() / this.turnRadius * 10;
      if(this.rolling)
      {
         _loc2_ /= 2;
      }
      if(_loc2_ > this.maxTurn)
      {
         _loc2_ = this.maxTurn;
      }
      else if(_loc2_ < - this.maxTurn)
      {
         _loc2_ = - this.maxTurn;
      }
      if(this.jumping)
      {
         this.spinDegs -= _loc2_;
         this.angle -= _loc2_;
      }
      else
      {
         this.spinDegs = 0;
         this.angle -= _loc2_;
      }
      if(this.angle < 0)
      {
         this.angle += 360;
      }
      this.thisClip_mc._rotation = this.angle;
      if(this.angle > 90 && this.angle < 270 || this.angle < -90 && this.angle > -270)
      {
         this.direction = "left";
      }
      else
      {
         this.direction = "right";
      }
      if(!this.turningLeft)
      {
         this.clearState();
         this.turningLeft = true;
         if(!this.rolling)
         {
            this.thisClip_mc.dolphin_mc.gotoAndStop("turningLeft");
         }
      }
   }
   function turn_right()
   {
      var _loc2_ = this.get_vz() / this.turnRadius * 10;
      if(this.rolling)
      {
         _loc2_ /= 2;
      }
      if(_loc2_ > this.maxTurn)
      {
         _loc2_ = this.maxTurn;
      }
      else if(_loc2_ < - this.maxTurn)
      {
         _loc2_ = - this.maxTurn;
      }
      if(this.jumping)
      {
         this.angle += _loc2_;
         this.spinDegs += _loc2_;
      }
      else
      {
         this.spinDegs = 0;
         this.angle += _loc2_;
      }
      if(this.angle >= 360)
      {
         this.angle -= 360;
      }
      this.thisClip_mc._rotation = this.angle;
      if(this.angle > 90 && this.angle < 270 || this.angle < -90 && this.angle > -270)
      {
         this.direction = "left";
      }
      else
      {
         this.direction = "right";
      }
      if(!this.turningRight)
      {
         this.clearState();
         this.turningRight = true;
         if(!this.rolling)
         {
            this.thisClip_mc.dolphin_mc.gotoAndStop("turningRight");
         }
      }
   }
   function set_vz(newSpeed)
   {
      this.set_vx(Math.cos(this.angle * 3.141592653589793 / 180) * newSpeed);
      this.set_vy(Math.sin(this.angle * 3.141592653589793 / 180) * newSpeed);
   }
   function get_vz()
   {
      return Math.sqrt(this.vx * this.vx + this.vy * this.vy);
   }
   function get_crash_vz()
   {
      return Math.sqrt(this.crash_vx * this.crash_vx + this.crash_vy * this.crash_vy);
   }
   function set_crash_vz(newSpeed)
   {
      this.set_crash_vx(Math.cos(this.crash_angle * 3.141592653589793 / 180) * newSpeed);
      this.set_crash_vy(Math.sin(this.crash_angle * 3.141592653589793 / 180) * newSpeed);
   }
   function get_clip()
   {
      if(this.thisClip_mc != null)
      {
         return this.thisClip_mc;
      }
      trace("this object doesn\'t have a clip associated with it");
   }
   function get_power()
   {
      if(power >= 0)
      {
         return power;
      }
      trace("this object doesn\'t have a valid power specified");
      return 0;
   }
   function get_vx()
   {
      return this.vx + this.crash_vx;
   }
   function set_vx(new_vx)
   {
      this.vx = new_vx;
   }
   function get_crash_vx()
   {
      return this.crash_vx;
   }
   function set_crash_vx(new_vx)
   {
      this.crash_vx = new_vx;
   }
   function get_stamina()
   {
      return this.stamina;
   }
   function set_stamina(new_stam)
   {
      this.stamina = new_stam;
   }
   function get_vy()
   {
      return this.vy + this.crash_vy;
   }
   function set_vy(new_vy)
   {
      if(new_vy != null)
      {
         this.vy = new_vy;
         return true;
      }
      trace("Error: parameter undefined in function set_vy");
      return false;
   }
   function get_crash_vy()
   {
      return this.crash_vy;
   }
   function set_crash_vy(new_vy)
   {
      this.crash_vy = new_vy;
   }
   function get_weight()
   {
      if(this.weight >= 0)
      {
         return this.weight;
      }
      trace("this object doesn\'t have a valid weight specified");
      return 0;
   }
   function set_weight(newWgt)
   {
      if(newWgt >= 0)
      {
         this.weight = newWgt;
         return true;
      }
      trace("Error: Weight must be equal to or greater than zero");
      return false;
   }
   function get_vMax()
   {
      return vMax + this.vBoost;
   }
   function set_vBoost(newBoost)
   {
      this.vBoost = newBoost;
      if(this.thisGame.highest_speed < this.get_vz())
      {
         this.thisGame.highest_speed = this.get_vz();
      }
   }
   function get_vBoost()
   {
      return this.vBoost;
   }
   function set_staminaBoost(newBoost)
   {
      this.staminaBoost = newBoost;
   }
   function get_staminaBoost()
   {
      return this.staminaBoost;
   }
   function set_powerBoost(newBoost)
   {
      this.powerBoost = newBoost;
   }
   function get_powerBoost()
   {
      return this.powerBoost;
   }
   function set_angle(newAngl)
   {
      this.angle = newAngl;
   }
   function get_angle()
   {
      return this.angle;
   }
   function set_crash_angle(newAngl)
   {
      this.crash_angle = newAngl;
   }
   function get_crash_angle()
   {
      return this.crash_angle;
   }
   function get_direction()
   {
      return this.direction;
   }
   function get_turn_radius()
   {
      return this.turnRadius;
   }
   function get_turnSpeed()
   {
      return this.turnSpeed;
   }
}
