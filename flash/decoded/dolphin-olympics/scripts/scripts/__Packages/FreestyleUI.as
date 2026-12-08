class FreestyleUI extends UI implements Observer
{
   var final_score_txt;
   var g;
   var jumpTally_txt;
   var liveScore_txt;
   var playerName;
   var score;
   var scoreBoard;
   var score_mc;
   var score_txt;
   var set_stamina_bar;
   var tallyHeight;
   var tallyTextHeight;
   var thisGame;
   var thisPlayer;
   var thisUI;
   var timer_txt;
   var ui;
   var ui_mc;
   var frontFlip_txt = "";
   var backFlip_txt = "";
   var roll_txt = "";
   var niceEntry_txt = "";
   var miscScore_txt = "";
   var helpShowing = false;
   var primary = ["","Double","Triple","Quadruple","Quintuple","Sextuple","Septuple","Octuple","Nonuple","Decuple"];
   function FreestyleUI(target_mc, g, p)
   {
      super(target_mc,g,p);
      this.thisPlayer = p;
      this.thisGame = g;
      this.frontFlip_txt = "";
      this.backFlip_txt = "";
      this.roll_txt = "";
      this.score_txt = this.ui_mc.score_txt;
      this.timer_txt = this.ui_mc.timer_txt;
      this.final_score_txt = this.ui_mc.game_over_mc.final_score_txt;
      this.score = 0;
      var _loc3_ = new Object();
      _loc3_.x = Stage.width / 2;
      _loc3_.y = Stage.height / 2;
      this.ui_mc.globalToLocal(_loc3_);
      this.ui_mc.feedback_mc._x = _loc3_.x;
      this.ui_mc.feedback_mc._y = _loc3_.y;
      this.jumpTally_txt = this.ui_mc.feedback_mc.generic_txt;
      this.jumpTally_txt.text = "";
      this.tallyHeight = this.jumpTally_txt._y;
      this.tallyTextHeight = this.jumpTally_txt._height;
      this.liveScore_txt = this.ui_mc.feedback_mc.generic2_txt;
      this.liveScore_txt.text = "";
      this.score_mc = this.ui_mc.feedback_mc.game_over_mc.score_mc;
      this.thisUI = this;
   }
   function set_timer(newTime)
   {
      var _loc4_ = Math.floor(newTime / 60);
      var _loc2_ = newTime % 60;
      if(_loc2_ < 10)
      {
         _loc2_ = "0" + _loc2_;
      }
      var _loc3_ = _loc4_ + ":" + _loc2_;
      this.timer_txt.text = _loc3_;
   }
   function set_score(newScore)
   {
      this.score_txt.text = String(newScore);
   }
   function set_livescore(newScore, multiplier)
   {
      this.liveScore_txt.text = String(newScore);
      if(multiplier > 1)
      {
         this.liveScore_txt.text += " x" + multiplier;
      }
   }
   function clear_livescore()
   {
      this.liveScore_txt.text = "";
   }
   function formatFlips()
   {
      var _loc5_;
      if(this.thisGame.frontFlipCount > 0)
      {
         _loc5_ = this.buildQuant(this.thisGame.frontFlipCount) + "Front Flip";
         this.frontFlip_txt = _loc5_;
      }
      var _loc4_;
      if(this.thisGame.backFlipCount > 0)
      {
         _loc4_ = this.buildQuant(this.thisGame.backFlipCount) + "Back Flip";
         this.backFlip_txt = _loc4_;
      }
      var _loc3_;
      if(this.thisGame.neCount > 0)
      {
         _loc3_ = this.buildQuant(this.thisGame.neCount) + "Nice Entry";
         this.niceEntry_txt = _loc3_;
      }
      var _loc2_;
      if(this.thisGame.rollCount > 0)
      {
         _loc2_ = this.buildQuant(this.thisGame.rollCount) + "Corkscrew";
         this.roll_txt = _loc2_;
      }
   }
   function buildQuant(i)
   {
      i -= 1;
      var _loc2_ = "";
      if(i < this.primary.length)
      {
         _loc2_ = this.primary[i];
      }
      else
      {
         _loc2_ = i + 1 + "-Tuple";
      }
      if(i > 0)
      {
         return _loc2_ + " ";
      }
      return _loc2_;
   }
   function broadcast(message)
   {
      if(message == "Front Flip")
      {
         this.formatFlips();
      }
      else if(message == "Back Flip")
      {
         this.formatFlips();
      }
      else if(message == "Nice Entry")
      {
         this.formatFlips();
      }
      else if(message == "Barrel Roll")
      {
         this.formatFlips();
      }
      else if(this.miscScore_txt != "")
      {
         this.miscScore_txt = this.miscScore_txt + " + " + message;
      }
      else
      {
         this.miscScore_txt = message;
      }
      var _loc2_ = [this.frontFlip_txt,this.backFlip_txt,this.roll_txt,this.niceEntry_txt,this.miscScore_txt];
      var _loc4_ = 0;
      var _loc3_;
      while(_loc4_ < _loc2_.length)
      {
         _loc3_ = _loc4_ + 1;
         while(_loc3_ < _loc2_.length)
         {
            if(_loc2_[_loc4_] != "" && _loc2_[_loc3_] != "")
            {
               _loc2_[_loc4_] += " + ";
               break;
            }
            _loc3_ = _loc3_ + 1;
         }
         _loc4_ = _loc4_ + 1;
      }
      var _loc5_ = "";
      _loc4_ = 0;
      while(_loc4_ < _loc2_.length)
      {
         _loc5_ += _loc2_[_loc4_];
         _loc4_ = _loc4_ + 1;
      }
      this.jumpTally_txt.text = _loc5_;
      var _loc7_ = this.jumpTally_txt.textHeight;
      var _loc9_ = this.jumpTally_txt._height;
      var _loc8_;
      if(_loc7_ > _loc9_)
      {
         _loc8_ = _loc7_ - _loc9_ + 5;
         this.jumpTally_txt._height += _loc8_;
         this.jumpTally_txt._y -= _loc8_;
      }
   }
   function clear_broadcast()
   {
      this.jumpTally_txt.text = "";
      this.liveScore_txt.text = "";
      this.frontFlip_txt = "";
      this.backFlip_txt = "";
      this.roll_txt = "";
      this.niceEntry_txt = "";
      this.miscScore_txt = "";
      this.jumpTally_txt._y = this.tallyHeight;
      this.jumpTally_txt._height = this.tallyTextHeight;
   }
   function update(o, infoObj)
   {
      switch(infoObj)
      {
         case "score":
            this.set_score(this.thisGame.get_score());
            break;
         case "game over":
            this.thisUI.ui_mc.feedback_mc.game_over_mc._visible = true;
            this.thisUI.score_mc.error_txt.text = "";
            this.ui_mc.feedback_mc.game_over_mc.final_score_txt.text = this.thisGame.get_score();
            this.ui_mc.feedback_mc.game_over_mc.play();
            this.ui_mc.feedback_mc.game_over_mc.restart_btn.g = this.thisGame;
            this.ui_mc.feedback_mc.game_over_mc.restart_btn.onRelease = function()
            {
               trace("pressed");
               this.g.startGame();
            };
            this.ui_mc.feedback_mc.game_over_mc.score_mc.score_btn.ui = this;
            this.ui_mc.feedback_mc.game_over_mc.score_mc.score_btn.thisGame = this.thisGame;
            this.ui_mc.feedback_mc.game_over_mc.score_mc.score_btn.onRelease = function()
            {
               var _loc2_ = this.ui;
               var _loc3_ = _loc2_.score_mc.name_ti.text;
               var _loc6_ = this.score_mc.error_txt;
               var _loc4_;
               if(_loc3_ != "")
               {
                  _loc4_ = new Array();
                  _loc4_.push({name:_loc3_,score:this.thisGame.longest_jump / 50});
                  _loc4_.push({name:_loc3_,score:this.thisGame.highest_jump / 50});
                  _loc4_.push({name:_loc3_,score:this.thisGame.biggest_splash / 4});
                  _loc4_.push({name:_loc3_,score:this.thisGame.longest_tailslide / 50});
                  _loc4_.push({name:_loc3_,score:this.thisGame.highest_speed * 31 / 50});
                  _loc2_.score_mc.error_txt.text = "";
                  _loc2_.scoreBoard.addScore(_loc3_,_loc2_.thisGame.get_score(),_loc4_);
                  _loc2_.togglePause();
                  _loc2_.toggle_scores();
                  _loc2_.ui_mc.feedback_mc.game_over_mc._visible = false;
                  _loc2_.ui_mc.feedback_mc.game_over_mc.stop();
               }
               else
               {
                  _loc2_.score_mc.error_txt.text = "Please enter your name";
               }
            };
            break;
         case "game starting":
            this.ui_mc.feedback_mc.game_over_mc.gotoAndStop(1);
            this.set_score(this.thisGame.get_score());
            this.ui_mc.stamina_bar_mc._yscale = this.thisPlayer.get_stamina();
            break;
         case "stamina changed":
            this.set_stamina_bar();
            break;
         case "exhausted":
            this.ui_mc.feedback_mc.exhausted_mc.play();
            break;
         case "clearTimer done":
            this.jumpTally_txt.text = "";
            this.liveScore_txt.text = "";
         default:
            return;
      }
   }
   function submitName()
   {
      this.scoreBoard.addScore(this.playerName,this.thisGame.get_score());
   }
   function toggleHelp()
   {
      if(!this.helpShowing)
      {
         this.ui_mc.feedback_mc.controls_mc.bypass = true;
         this.ui_mc.feedback_mc.controls_mc.gotoAndStop(1);
         this.helpShowing = true;
      }
      else
      {
         this.ui_mc.feedback_mc.controls_mc.gotoAndStop("end");
         this.ui_mc.feedback_mc.controls_mc.bypass = false;
         this.helpShowing = false;
      }
   }
}
