class Game extends Observable implements Observer
{
   var GRAVITY;
   var MAX_VX;
   var MAX_VY;
   var WATER_FRICTION;
   var chirping_sound;
   var initialized;
   var jump_controller;
   var jump_sound;
   var jump_vx;
   var jump_vy;
   var landingInfo;
   var landing_sound;
   var mathDeluxe;
   var origin_mc;
   var over;
   var player;
   var playing;
   var slide_controller;
   var sounds;
   var starting;
   var swim_controller;
   var swim_sound;
   var thisClip_mc;
   var thisLevel;
   var utility;
   static var FRAMERATE;
   var jumpTimer = 0;
   var landingTimer = 0;
   var crashTimer = 0;
   var slideTimer = 0;
   var jump_xTotal = 0;
   var jump_yTotal = 0;
   var slide_distance = 0;
   var paused = false;
   var longest_jump = 0;
   var highest_jump = 0;
   var biggest_splash = 0;
   var longest_tailslide = 0;
   var highest_speed = 0;
   var records = [Game.prototype.longest_jump,Game.prototype.highest_jump,Game.prototype.biggest_splash,Game.prototype.longest_tailslide,Game.prototype.highest_speed];
   function Game(target_mc)
   {
      super();
      FRAMERATE = 31;
      this.GRAVITY = 0.45;
      this.WATER_FRICTION = 0.2;
      this.MAX_VY = 1.5;
      this.MAX_VX = 2.5;
      this.origin_mc = target_mc;
      this.thisClip_mc = target_mc;
      this.player = new Player(this.thisClip_mc,this,Stage.width / 2,Stage.height / 2,1,50,0,0);
      this.thisLevel = new Level(this,"background");
      this.jump_controller = new JumpController(this.player,this);
      this.jump_controller.disable();
      this.slide_controller = new SlideController(this.player,this);
      this.slide_controller.disable();
      this.swim_controller = new SwimController(this.player,this);
      this.landingInfo = new Object();
      this.playing = true;
      this.initialized = false;
      this.starting = false;
      this.over = false;
      this.sounds = new Array();
      this.landing_sound = new Sound(this.thisClip_mc);
      this.landing_sound.attachSound("watersplash.wav");
      this.landing_sound.setVolume(50);
      this.chirping_sound = new Sound(this.player.get_clip());
      this.chirping_sound.attachSound("dolphin1.wav");
      this.swim_sound = new util.SoundLoop("underwater.wav",true);
      this.jump_sound = new util.SoundLoop("seashore.wav",true);
      this.mathDeluxe = new util.MathDeluxe();
      this.jump_vx = 0;
      this.jump_vy = 0;
      this.utility = new util.Util();
   }
   function gameLoop()
   {
      if(!this.initialized)
      {
         this.initSound();
         this.initialized = true;
         this.swim_sound.resume();
      }
      var _loc2_;
      var _loc12_;
      var _loc7_;
      var _loc3_;
      var _loc5_;
      var _loc8_;
      var _loc4_;
      var _loc10_;
      var _loc9_;
      var _loc6_;
      var _loc11_;
      if(!this.over && !this.paused)
      {
         _loc2_ = this.player.get_clip();
         _loc12_ = this.thisLevel.getTop();
         if(_loc2_._y <= _loc12_)
         {
            if(!this.player.jumping && !this.player.sliding)
            {
               _loc7_ = this.player.get_vx();
               _loc3_ = this.player.get_angle();
               if(_loc3_ > 180 && _loc3_ < 210 && _loc7_ < -2 && this.player.slideReady)
               {
                  this.swim_controller.disable();
                  this.slide_controller.enable(this.player);
                  this.player.startSlide("left");
               }
               else if(_loc3_ < 360 && _loc3_ > 330 && _loc7_ > 2 && this.player.slideReady)
               {
                  this.player.startSlide("right");
                  this.swim_controller.disable();
                  this.slide_controller.enable(this.player);
               }
               else
               {
                  this.player.jumping = true;
                  this.jump_xTotal = 0;
                  this.jump_yTotal = 0;
                  this.landingInfo.takeOffAngle = this.player.get_angle();
                  this.landingInfo.bestLandingAngle = 360 - this.landingInfo.takeOffAngle;
                  this.slide_controller.disable();
                  this.swim_controller.disable();
                  this.jump_controller.enable(this.player);
                  this.thisLevel.splash(Stage.width / 2,Stage.height / 2,this.player.get_vz());
               }
               this.swim_sound.pause();
               this.jump_sound.resume();
            }
            else if(this.player.sliding)
            {
               if(this.slideTimer == 3)
               {
                  this.thisLevel.splash(Stage.width / 2,Stage.height / 2,Math.abs(this.player.get_vx()));
                  this.landing_sound.start(Math.random() * 3,1);
                  this.slideTimer = 0;
               }
               this.player.slide();
               this.slide_distance += this.player.get_vx();
               this.slideTimer++;
            }
            else if(this.player.jumping)
            {
               _loc5_ = this.player.get_vy();
               this.player.set_vy(_loc5_ + this.GRAVITY);
               this.jump_xTotal += Math.abs(this.player.get_vx());
               if(_loc5_ < 0)
               {
                  this.jump_yTotal -= _loc5_;
               }
               this.jumpTimer++;
            }
         }
         else if(this.player.jumping)
         {
            this.player.jumping = false;
            this.player.landing = true;
            this.jump_xTotal = Math.abs(this.jump_xTotal);
            if(this.jump_xTotal > this.longest_jump)
            {
               this.longest_jump = this.jump_xTotal;
            }
            if(this.jump_yTotal > this.highest_jump)
            {
               this.highest_jump = this.jump_yTotal;
            }
            this.jump_yTotal = 0;
            this.jump_xTotal = 0;
            clearInterval(this.player.get_restID());
            this.jump_controller.disable();
            this.slide_controller.disable();
            this.landingInfo.realLandingAngle = this.player.get_angle();
            if(this.landingInfo.realLandingAngle > 270 && this.landingInfo.bestLandingAngle < 90)
            {
               _loc8_ = 360 - this.landingInfo.realLandingAngle + this.landingInfo.bestLandingAngle;
            }
            else
            {
               _loc8_ = Math.abs(Math.abs(this.landingInfo.realLandingAngle) - Math.abs(this.landingInfo.bestLandingAngle));
            }
            if(_loc8_ > 28)
            {
               _loc4_ = _loc8_ / 10;
               _loc10_ = this.player.get_vx() / _loc4_;
               this.player.set_crash_vx(_loc10_);
               this.player.set_vx(0);
               _loc9_ = this.player.get_vy() / _loc4_;
               this.player.set_crash_vy(_loc9_);
               this.player.set_vy(0);
               this.nice_entry(false);
            }
            else if(this.jumpTimer > 40)
            {
               this.nice_entry(true);
            }
            this.player.set_crash_angle(this.landingInfo.bestLandingAngle);
            this.jumpTimer = 0;
            _loc6_ = (_loc4_ + this.player.get_vy()) * 6;
            if(_loc6_ > this.biggest_splash)
            {
               this.biggest_splash = _loc6_;
            }
            this.thisLevel.splash(Stage.width / 2,Stage.height / 2,_loc6_);
            this.jump_sound.pause();
            this.landing_sound.start(0,1);
            this.swim_sound.resume();
         }
         else if(this.player.sliding)
         {
            this.player.sliding = false;
            this.player.landing = true;
            this.slide_controller.disable();
         }
         else if(this.player.landing)
         {
            if(this.landingTimer >= 0)
            {
               this.swim_controller.enable(this.player);
               this.player.landing = false;
               this.landingTimer = 0;
               if(Key.isDown(38))
               {
                  this.swim_controller.onKeyDown();
               }
            }
            else
            {
               this.landingTimer++;
               this.applyFriction();
            }
         }
         else if(_loc2_._y > this.thisLevel.getBottom())
         {
            this.swim_controller.disable();
            _loc11_ = -7;
            this.player.set_crash_vy(_loc11_);
            _loc2_.dolphin_mc.gotoAndPlay("crashingRight");
            this.player.set_crash_angle(- this.player.get_angle());
            this.player.set_vy(0);
            _loc2_._y -= 5;
            this.player.hitFloor = true;
         }
         else if(this.player.hitFloor)
         {
            if(this.crashTimer >= 20)
            {
               this.player.hitFloor = false;
               this.player.set_crash_vy(0);
               this.player.set_vBoost(0);
               this.swim_controller.enable(this.player);
               _loc2_.dolphin_mc.gotoAndPlay("accelerating");
               this.crashTimer = 0;
            }
            else
            {
               this.crashTimer++;
               this.applyFriction();
            }
         }
         else
         {
            this.applyFriction();
         }
         this.thisLevel.scrollLevel(this.player.get_vx(),this.player.get_vy());
      }
   }
   function applyFriction()
   {
      var _loc3_ = this.player.get_vz();
      var _loc2_ = this.player.get_crash_vz();
      var _loc4_;
      if(_loc3_ > 1)
      {
         _loc4_ = _loc3_ - this.WATER_FRICTION;
         this.player.set_vz(_loc4_);
      }
      else if(_loc3_ < -1)
      {
         _loc4_ = _loc3_ + this.WATER_FRICTION;
         this.player.set_vz(_loc4_);
      }
      else
      {
         this.player.set_vy(this.GRAVITY);
      }
      if(_loc2_ > 0.05)
      {
         _loc4_ = _loc2_ - this.WATER_FRICTION;
         this.player.set_crash_vz(_loc4_);
      }
      else if(_loc2_ < -0.05)
      {
         _loc4_ = _loc2_ + this.WATER_FRICTION;
         this.player.set_crash_vz(_loc4_);
      }
      else if(_loc2_ < _loc3_ && _loc2_ != 0)
      {
         this.player.set_vz(_loc3_ + _loc2_);
         this.player.set_crash_vz(0);
         this.player.set_crash_angle(this.player.get_angle());
      }
   }
   function endSlide()
   {
      this.slide_distance = Math.abs(this.slide_distance);
      trace("FINAL slide_distance= " + this.slide_distance);
      if(this.slide_distance > this.longest_tailslide)
      {
         this.longest_tailslide = this.slide_distance;
      }
      this.slide_distance = 0;
   }
   function toDegrees(angleInRadians)
   {
      return angleInRadians / 3.141592653589793 * 180;
   }
   function toRadians(angleInDegrees)
   {
      return angleInDegrees / 180 * 3.141592653589793;
   }
   function update(o, infoObj)
   {
   }
   function nice_entry(yes)
   {
      if(yes)
      {
         this.player.set_vBoost(this.player.get_vBoost() + 2);
      }
      else
      {
         this.player.set_vBoost(0);
      }
   }
   function initSound()
   {
      this.swim_sound.setVolume(50);
      this.swim_sound.start(0,1);
      this.swim_sound.pause();
      this.jump_sound.setVolume(50);
      this.jump_sound.start(0,1);
      this.jump_sound.pause();
   }
   function get_player()
   {
      return this.player;
   }
   function startGame()
   {
      this.thisLevel.updateBG();
   }
   function restartGame()
   {
      this.startGame();
   }
   function terminate()
   {
      this.thisClip_mc.swapDepths(555111);
      this.thisClip_mc.removeMovieClip();
   }
   function pauseGame()
   {
      this.paused = true;
      if(this.player.jumping)
      {
         this.jump_controller.disable();
      }
      else if(this.player.sliding)
      {
         this.slide_controller.disable();
      }
      else
      {
         this.swim_controller.disable();
      }
   }
   function resumeGame()
   {
      this.paused = false;
      if(this.player.jumping)
      {
         this.jump_controller.enable(this.player,this);
      }
      else if(this.player.sliding)
      {
         this.slide_controller.enable(this.player,this);
      }
      else
      {
         this.swim_controller.enable(this.player,this);
      }
   }
   function endGame()
   {
   }
   function get_clip()
   {
      return this.thisClip_mc;
   }
   function get_frameRate()
   {
      return FRAMERATE;
   }
}
