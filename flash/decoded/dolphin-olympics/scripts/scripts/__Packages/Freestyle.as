class Freestyle extends Game
{
   var addObserver;
   var celebHeight;
   var changed;
   var chirping_sound;
   var endID;
   var flips;
   var gameTime;
   var gameTimer;
   var gameover_controller;
   var jumpTimer;
   var jumpTotal;
   var jump_controller;
   var jump_sound;
   var jump_xTotal;
   var jump_yTotal;
   var lastJump;
   var marsHeight;
   var mathDeluxe;
   var multiplier;
   var notifyObservers;
   var over;
   var paused;
   var player;
   var score;
   var scoreTimer;
   var scoring;
   var swim_controller;
   var swim_sound;
   var thisClip_mc;
   var thisLevel;
   var totalDegs;
   var ui;
   var watchingSlide = false;
   var lastSlideTime = 0;
   var backFlipCount = 0;
   var frontFlipCount = 0;
   var rollCount = 0;
   var neCount = 0;
   var frontRewindCount = 0;
   var backRewindCount = 0;
   var slideCount = 0;
   var counters = [Freestyle.prototype.backFlipCount,Freestyle.prototype.frontFlipCount,Freestyle.prototype.frontRewindCount,Freestyle.prototype.backRewindCount,Freestyle.prototype.slideCount];
   var celebrating = false;
   var hailed = false;
   var mars = false;
   function Freestyle(target_mc)
   {
      super(target_mc);
      this.ui = new FreestyleUI(this.thisClip_mc,this,this.player);
      this.player.ui = this.ui;
      this.player.addObserver(this.ui);
      this.addObserver(this.ui);
      this.score = 0;
      this.gameTime = 120;
      this.gameTimer = new Timer(this.gameTime,"gameTimer");
      this.gameTimer.addObserver(this);
      this.gameTimer.startTimer();
      this.totalDegs = 0;
      this.multiplier = 0;
      this.flips = 0;
      this.jumpTotal = 0;
      this.lastJump = "none";
      this.watchingSlide = false;
      var _loc4_ = this.thisLevel.get_clip();
      var _loc3_ = new Object();
      _loc3_.x = 0;
      _loc3_.y = _loc4_.celebrate_mc._y;
      _loc4_.localToGlobal(_loc3_);
      this.celebHeight = - _loc3_.y;
      _loc3_.y = _loc4_.mars_mc._y;
      _loc4_.localToGlobal(_loc3_);
      this.marsHeight = - _loc3_.y;
      this.startGame();
   }
   function endGame()
   {
      super.endGame();
      if(!this.player.jumping && !this.player.landing && !this.player.sliding)
      {
         this.changed = true;
         this.over = true;
         this.jump_controller.disable();
         this.swim_controller.disable();
         this.swim_sound.pause();
         this.jump_sound.pause();
         this.player.set_vBoost(0);
         trace("still scoring...");
         if(!this.scoring)
         {
            trace("game over, not scoring");
            clearInterval(this.endID);
            this.notifyObservers("game over");
         }
      }
   }
   function startGame()
   {
      this.ui.clear_livescore();
      this.ui.clear_broadcast();
      this.gameTimer.resetTimer();
      this.gameTimer.startTimer();
      this.scoreTimer.resetTimer();
      this.jumpTotal = 0;
      this.set_score(0);
      this.player.set_stamina(100);
      this.player.set_vx(0);
      this.player.set_vy(0);
      this.player.set_crash_vx(0);
      this.player.set_crash_vy(0);
      this.player.set_vBoost(0);
      this.over = false;
      this.changed = true;
      this.notifyObservers("game starting");
      this.gameover_controller.disable();
      this.swim_controller.enable(this.player);
      this.thisLevel.get_clip()._x = 0;
      this.thisLevel.get_clip()._y = 0;
   }
   function set_score(newScore, add)
   {
      if(add)
      {
         this.score += newScore;
      }
      else
      {
         this.score = newScore;
      }
      this.changed = true;
      this.notifyObservers("score");
   }
   function get_score()
   {
      return this.score;
   }
   function nice_entry(yes)
   {
      if(yes)
      {
         this.player.set_vBoost(this.player.get_vBoost() + 2);
         this.multiplier++;
         this.neCount++;
         this.jumpTotal += Math.floor(this.jumpTimer * 1.23);
         this.ui.set_livescore(this.jumpTotal,this.multiplier);
         this.lastJump = "Nice Entry";
         this.ui.broadcast("Nice Entry");
      }
      else
      {
         this.player.set_vBoost(0);
         this.lastJump = "";
         this.neCount = 0;
      }
   }
   function update(o, infoObj)
   {
      switch(infoObj)
      {
         case "gameTimer done":
            this.endID = setInterval(this,"endGame",100);
            break;
         case "Barrel Roll":
            this.rollCount++;
            this.jumpTotal += 150;
            this.lastJump = "Corkscrew";
            this.multiplier += 1 / this.rollCount;
            this.multiplier = this.mathDeluxe.roundTo(this.multiplier,2);
            this.ui.set_livescore(this.jumpTotal,this.multiplier);
            this.ui.broadcast("Barrel Roll");
            break;
         case "scoreTimer done":
            if(!this.player.jumping && !this.player.sliding)
            {
               this.jumpTotal *= this.multiplier;
               this.set_score(Math.round(this.jumpTotal),true);
               this.lastJump = "none";
               this.flips = 0;
               this.jumpTotal = 0;
               this.player.spinDegs = 0;
               this.totalDegs = 0;
               this.multiplier = 0;
               this.ui.clear_broadcast();
               this.backFlipCount = 0;
               this.frontFlipCount = 0;
               this.frontRewindCount = 0;
               this.backRewindCount = 0;
               this.neCount = 0;
               this.slideCount = 0;
               this.rollCount = 0;
               this.watchingSlide = false;
               this.scoring = false;
            }
         default:
            return;
      }
   }
   function watch_jump()
   {
      var _loc2_ = this.player.spinDegs;
      var _loc3_ = this.player.rollCount;
      if(_loc2_ >= 360)
      {
         if(this.lastJump == "Back Flip")
         {
            this.ui.broadcast("Backside Rewind");
            this.jumpTotal += 750;
            this.lastJump = "Backside Rewind";
            this.backRewindCount++;
            this.multiplier += 1 / this.backRewindCount;
         }
         else
         {
            this.jumpTotal += 500;
            this.lastJump = "Front Flip";
            this.frontFlipCount++;
            this.multiplier += 1 / this.frontFlipCount;
            this.ui.broadcast("Front Flip");
         }
         this.player.spinDegs = 0;
         this.multiplier = this.mathDeluxe.roundTo(this.multiplier,2);
         this.ui.set_livescore(this.jumpTotal,this.multiplier);
      }
      else if(_loc2_ <= -360)
      {
         if(this.lastJump == "Front Flip")
         {
            this.ui.broadcast("Frontside Rewind");
            this.jumpTotal += 750;
            this.lastJump = "Frontside Rewind";
            this.frontRewindCount++;
            this.multiplier += 1 / this.frontRewindCount;
         }
         else
         {
            this.jumpTotal += 500;
            this.lastJump = "Back Flip";
            this.backFlipCount++;
            this.multiplier += 1 / this.backFlipCount;
            this.ui.broadcast("Back Flip");
         }
         this.player.spinDegs = 0;
         this.multiplier = this.mathDeluxe.roundTo(this.multiplier,2);
         this.ui.set_livescore(this.jumpTotal,this.multiplier);
      }
   }
   function watch_slide()
   {
      if(!this.watchingSlide)
      {
         this.watchingSlide = true;
         this.ui.broadcast("Tailslide");
         this.slideCount += 1;
         this.multiplier += 1 / this.slideCount;
         this.multiplier = this.mathDeluxe.roundTo(this.multiplier,2);
         this.jumpTotal += 150;
         this.chirping_sound.start(0,1);
      }
      this.jumpTotal += Math.floor(this.player.slideTime * 2);
      this.ui.set_livescore(this.jumpTotal,this.multiplier);
   }
   function tally_jump()
   {
      this.scoring = true;
      this.scoreTimer = new Timer(1,"scoreTimer");
      this.scoreTimer.addObserver(this);
      this.scoreTimer.startTimer();
   }
   function celebrate()
   {
      if(!this.celebrating)
      {
         this.celebrating = true;
         this.thisLevel.fireworks();
         this.ui.broadcast("Celebration!");
         this.jumpTotal += 1000;
         this.multiplier++;
         this.ui.set_livescore(this.jumpTotal,this.multiplier);
      }
   }
   function mission_to_mars()
   {
      this.thisLevel.get_clip().mars_mc.gotoAndPlay("show_alien");
      this.mars = true;
      this.ui.broadcast("Mission to Mars!");
      this.jumpTotal += 1500;
      this.multiplier++;
      this.ui.set_livescore(this.jumpTotal,this.multiplier);
   }
   function hail_mary()
   {
      this.hailed = true;
      this.ui.broadcast("Hail Mary!");
      this.jumpTotal += 1500;
      this.multiplier++;
      this.ui.set_livescore(this.jumpTotal,this.multiplier);
   }
   function pauseGame()
   {
      super.pauseGame();
      this.gameTimer.stopTimer();
   }
   function resumeGame()
   {
      super.resumeGame();
      if(!this.over)
      {
         this.gameTimer.startTimer();
      }
   }
   function gameLoop()
   {
      super.gameLoop();
      if(!this.over && !this.paused)
      {
         if(this.player.jumping)
         {
            this.watch_jump();
         }
         if(this.player.sliding)
         {
            this.watch_slide();
         }
         if(this.player.landing)
         {
            this.tally_jump();
            this.celebrating = false;
            this.hailed = false;
            this.mars = false;
         }
         if(this.jump_yTotal > this.celebHeight && this.jump_yTotal != 0)
         {
            this.celebrate();
         }
         if(this.jump_yTotal > this.marsHeight && this.mars == false)
         {
            this.mission_to_mars();
         }
         if(this.jump_xTotal > 3000 && this.hailed == false)
         {
            this.hail_mary();
         }
         this.ui.set_timer(this.gameTimer.getTimeLeft());
         this.ui.get_clip().stamina_bar_mc._yscale = this.player.get_stamina();
      }
   }
}
