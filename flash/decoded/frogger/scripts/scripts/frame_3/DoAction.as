function removeListeners()
{
   clearInterval(hideFlyID);
   clearInterval(showFlyID);
   clearInterval(hideCrocID);
   clearInterval(showCrocID);
   Key.removeListener(keyListener);
}
function updateLives()
{
   for(var _loc1_ in lives_mc)
   {
      if(typeof lives_mc[_loc1_] == "movieclip")
      {
         lives_mc[_loc1_].removeMovieClip();
      }
   }
   _loc1_ = lives;
   var _loc2_;
   while(_loc1_ > 1)
   {
      _loc2_ = lives_mc.life1_mc.duplicateMovieClip("life" + _loc1_ + "_mc",_loc1_);
      _loc2_._x = (_loc1_ - 1) * 12;
      _loc1_ = _loc1_ - 1;
   }
}
function updateScore(old)
{
   if(Math.floor(old / 10000) < Math.floor(score / 10000))
   {
      lives++;
      updateLives();
      snd_mc.gotoAndPlay("life");
   }
   score_txt.text = addCommas(score.toString());
}
function newFrog()
{
   newTimer();
   updateLives();
   if(lives < 1)
   {
      gameOver = true;
      removeListeners();
      lives_mc.gotoAndStop(1);
      frog_mc._visible = false;
      msg_mc.msg = "GAME OVER";
      msg_mc.gotoAndPlay(2);
      return undefined;
   }
   frogRow = maxRow = 12;
   frogCol = 7;
   frog_mc._visible = true;
   frog_mc.moving = true;
   frog_mc.dead = false;
   frog_mc.girl = false;
   frog_mc.dx = frog_mc.wdx = 0;
   frog_mc.dy = -1;
   frog_mc._x = 240;
   frog_mc._y = FROG_BOTTOM + 32;
   frog_mc._rotation = 0;
   frog_mc.onEnterFrame = frogMover;
}
function stopFrog()
{
   if(!frog_mc._visible || frog_mc.dead)
   {
      return undefined;
   }
   with(frog_mc)
   {
      moving = false;
      dx = dy = 0;
      if(girl)
      {
         gotoAndStop("sitGirl");
      }
      else
      {
         gotoAndStop("sit");
      }
   }
}
function killFrog()
{
   lives--;
   frog_mc.dead = true;
   frog_mc._rotation = 0;
   if(rowWater[frogRow])
   {
      frog_mc.gotoAndPlay("dieWater");
   }
   else
   {
      frog_mc.gotoAndPlay("dieLand");
   }
}
function frogHome(n)
{
   var _loc3_ = n;
   var _loc1_;
   var _loc2_;
   if(!(paused || !frog_mc._visible || frog_mc.dead))
   {
      _loc1_ = thisMC["home" + _loc3_ + "_mc"];
      if(_loc3_ == crocNum && _loc1_.croc || homeList[_loc3_ - 1])
      {
         killFrog();
      }
      else
      {
         _loc1_.gotoAndPlay("frog");
         var oldScore = score;
         if(timer_mc._visible)
         {
            var t = Math.round((timer_mc.time - 15) / 20);
            score += t * 10;
            msg_mc.msg = "TIME " + t;
            msg_mc.gotoAndPlay(2);
         }
         homeList[_loc3_ - 1] = true;
         homeTotal++;
         _loc2_ = 0;
         if(_loc3_ == flyNum)
         {
            _loc2_ += 200;
            _loc1_.bonus_mc.bonus = _loc2_;
            _loc1_.bonus_mc.gotoAndPlay(2);
         }
         if(frog_mc.girl)
         {
            _loc2_ += 200;
            _loc1_.bonus_mc.bonus = _loc2_;
            _loc1_.bonus_mc.gotoAndPlay(2);
         }
         score += _loc2_;
         if(homeTotal < HOME_TOTAL)
         {
            score += 40;
            newFrog();
         }
         else
         {
            score += 1000;
            level++;
            frog_mc._visible = false;
            newLevel = true;
            snd_mc.gotoAndPlay("level");
            msg_mc.msg = "LEVEL UP";
            msg_mc.gotoAndPlay(2);
         }
         updateScore(oldScore);
      }
   }
}
function frogMover()
{
   if(paused || !this._visible || frog_mc.dead)
   {
      return undefined;
   }
   if(this.dy < 0)
   {
      this._y -= 8;
      this.dy--;
      if(this.dy < -4)
      {
         stopFrog();
      }
   }
   else if(this.dy > 0)
   {
      this._y += 8;
      this.dy++;
      if(this.dy > 4)
      {
         stopFrog();
      }
   }
   if(this.dx < 0)
   {
      this._x -= 8;
      this.dx--;
      if(this.dx < -4)
      {
         stopFrog();
      }
   }
   else if(this.dx > 0)
   {
      this._x += 8;
      this.dx++;
      if(this.dx > 4)
      {
         stopFrog();
      }
   }
   for(var i in hitList)
   {
      var mc = eval(hitList[i]);
      if(mc._visible && this.hit_mc.hitTest(mc))
      {
         killFrog();
         return undefined;
      }
   }
   var r = (this._y - FROG_TOP) / 32;
   var c = (this._x - FROG_LEFT) / 32;
   if((frogRow != r || frogCol != c) && r == int(r))
   {
      if(rowWater[r])
      {
         for(var i in rowList[r])
         {
            if(this.hit_mc.hitTest(rowList[r][i]))
            {
               this.wdx = rowSpeed[r];
               break;
            }
            this.wdx = 0;
         }
         if(this.wdx == 0)
         {
            frogRow = r;
            killFrog();
            return undefined;
         }
      }
      else
      {
         this.wdx = 0;
      }
      if(r < maxRow)
      {
         maxRow = r;
         var oldScore = score;
         score += 10;
         updateScore(oldScore);
      }
      if(r == girlRow && logGirl_mc.girl_mc._visible && this.hit_mc.hitTest(logGirl_mc.girl_mc))
      {
         logGirl_mc.girl_mc._visible = false;
         this.girl = true;
         this.gotoAndStop("sitGirl");
         snd_mc.gotoAndPlay("bonus");
      }
      if(r == 0)
      {
         if(this.hit_mc.hitTest(home1_mc.hit_mc))
         {
            frogHome(1);
         }
         else if(this.hit_mc.hitTest(home2_mc.hit_mc))
         {
            frogHome(2);
         }
         else if(this.hit_mc.hitTest(home3_mc.hit_mc))
         {
            frogHome(3);
         }
         else if(this.hit_mc.hitTest(home4_mc.hit_mc))
         {
            frogHome(4);
         }
         else
         {
            if(!this.hit_mc.hitTest(home5_mc.hit_mc))
            {
               killFrog();
               return undefined;
            }
            frogHome(5);
         }
      }
   }
   else
   {
      this.wdx = 0;
   }
   frogRow = r;
   frogCol = c;
   this._x += this.wdx;
   if(this._x < FROG_LEFT - 6)
   {
      this._x = FROG_LEFT - 6;
      killFrog();
   }
   if(this._x > FROG_RIGHT + 6)
   {
      this._x = FROG_RIGHT + 6;
      killFrog();
   }
}
function objectMover()
{
   var _loc1_ = this;
   if(!paused)
   {
      _loc1_._x += _loc1_.dx;
      if(_loc1_.dx < 0 && _loc1_._x < - _loc1_._width)
      {
         _loc1_._x += 512 + _loc1_._width * 2;
      }
      if(_loc1_.dx > 0 && _loc1_._x > 512 + _loc1_._width)
      {
         _loc1_._x -= 512 + _loc1_._width * 2;
      }
   }
}
function timerMover()
{
   var _loc1_ = this;
   if(!(paused || !frog_mc._visible || frog_mc.dead))
   {
      if(_loc1_.time == 240)
      {
         _loc1_.top_mc.gotoAndStop(2);
         _loc1_.bar_mc.gotoAndStop(2);
         _loc1_.end_mc.gotoAndStop(2);
         snd_mc.gotoAndPlay("time");
      }
      if(_loc1_.time > 12)
      {
         _loc1_.top_mc._x = _loc1_.time / -8 - 5;
         _loc1_.bar_mc._width = - _loc1_.top_mc._x - 9;
         _loc1_.time--;
      }
      else
      {
         killFrog();
         msg_mc.msg = "TIME OVER";
         msg_mc.gotoAndPlay(2);
         _loc1_._visible = false;
         delete _loc1_.onEnterFrame;
      }
   }
}
function newTimer()
{
   with(timer_mc)
   {
      top_mc.gotoAndStop(1);
      bar_mc.gotoAndStop(1);
      end_mc.gotoAndStop(1);
   }
   timer_mc.time = 1200;
   timer_mc._visible = true;
   timer_mc.onEnterFrame = timerMover;
   timer_mc.onEnterFrame();
}
function setRow(n, dx, w, mcList)
{
   var _loc2_ = mcList;
   var _loc3_ = n;
   rowSpeed[_loc3_] = dx;
   rowWater[_loc3_] = w;
   rowList[_loc3_] = _loc2_;
   var _loc1_;
   for(var i in _loc2_)
   {
      _loc1_ = _loc2_[i];
      _loc1_.dx = dx;
      _loc1_.onEnterFrame = objectMover;
      if(_loc1_ == logGirl_mc)
      {
         girlRow = _loc3_;
         _loc1_.girl_mc._visible = false;
      }
   }
}
function resetHomes()
{
   newLevel = false;
   homeTotal = 0;
   homeList = [];
   var _loc1_ = HOME_TOTAL;
   while(_loc1_ > 0)
   {
      thisMC["home" + _loc1_ + "_mc"].gotoAndStop(1);
      thisMC.croc = false;
      homeList.push(false);
      _loc1_ = _loc1_ - 1;
   }
   flyNum = 0;
}
function snakeMover()
{
   var _loc1_ = this;
   var _loc2_;
   var _loc3_;
   if(!paused)
   {
      _loc1_.target._x += _loc1_.target.dx;
      if(_loc1_.target.dx < 0 && _loc1_.target._x < _loc1_.target.left || _loc1_.target.dx > 0 && _loc1_.target._x > _loc1_.target.right)
      {
         _loc1_.target.dx *= -1;
         _loc1_.target._xscale = _loc1_.target.dx <= 0 ? 100 : -100;
      }
      _loc2_ = logB1_mc._x < - logB1_mc._width + 4 || logB1_mc._x > 512 + logB1_mc._width - 4;
      _loc3_ = _loc1_._x < _loc1_.left || _loc1_._x > _loc1_.right;
      if(_loc1_.logWait)
      {
         if(!_loc2_)
         {
            return;
         }
         _loc1_.logWait = false;
         logB1_mc.snake_mc._visible = true;
      }
      if(_loc1_.target == logB1_mc.snake_mc && _loc2_ || _loc1_.target == _loc1_ && _loc3_)
      {
         if(Math.random() < 0.7)
         {
            _loc1_.target = logB1_mc.snake_mc;
            _loc1_._visible = false;
            _loc1_.logWait = true;
         }
         else
         {
            _loc1_.target = _loc1_;
            _loc1_._visible = true;
            logB1_mc.snake_mc._visible = false;
         }
      }
   }
}
function otterMover()
{
   var _loc1_ = this;
   var _loc2_;
   if(!paused)
   {
      _loc1_._x += _loc1_.dx;
      _loc2_ = _loc1_._x > 500;
      for(var _loc3_ in rowList[_loc1_.row])
      {
         if(_loc1_.hit_mc.hitTest(rowList[_loc1_.row][_loc3_]))
         {
            _loc2_ = true;
            break;
         }
      }
      if(_loc2_)
      {
         _loc1_.dx = int(Math.random() * 3) + 4;
         _loc1_.row = [1,3,4][int(Math.random() * 3)];
         _loc1_._x = -30;
         _loc1_._y = _loc1_.row * 32 + FROG_TOP;
      }
   }
}
function showCroc()
{
   if(paused)
   {
      return undefined;
   }
   clearInterval(showCrocID);
   hideCrocID = setInterval(hideCroc,4000);
   crocNum = int(Math.random() * HOME_TOTAL) + 1;
   if(!homeList[crocNum - 1] && crocNum != flyNum)
   {
      thisMC["home" + crocNum + "_mc"].gotoAndStop("croc");
   }
}
function hideCroc()
{
   if(paused)
   {
      return undefined;
   }
   clearInterval(hideCrocID);
   showCrocID = setInterval(showCroc,Math.random() * 2000 + 4000);
   if(!homeList[crocNum - 1])
   {
      thisMC["home" + crocNum + "_mc"].gotoAndStop(1);
   }
   crocNum = 0;
}
function showFly()
{
   if(paused)
   {
      return undefined;
   }
   clearInterval(showFlyID);
   hideFlyID = setInterval(hideFly,5000);
   flyNum = int(Math.random() * HOME_TOTAL) + 1;
   if(!homeList[flyNum - 1] && flyNum != crocNum)
   {
      thisMC["home" + flyNum + "_mc"].gotoAndStop("fly");
   }
}
function hideFly()
{
   if(paused)
   {
      return undefined;
   }
   clearInterval(hideFlyID);
   showFlyID = setInterval(showFly,Math.random() * 2000 + 4000);
   if(!homeList[flyNum - 1])
   {
      thisMC["home" + flyNum + "_mc"].gotoAndStop(1);
   }
   flyNum = 0;
}
var FROG_TOP = 37;
var FROG_BOTTOM = 421;
var FROG_LEFT = 16;
var FROG_RIGHT = 430;
var HOME_TOTAL = 5;
var frogCol;
var frogRow;
var maxRow;
var girlRow;
var rowSpeed;
var rowWater;
var rowList;
var homeList;
var hitList;
var homeTotal;
var flyNum;
var showFlyID;
var hideFlyID;
var showCrocID;
var hideCrocID;
var newLevel;
var thisMC = this;
quit_mc._visible = paused_mc._visible = _global.paused = false;
var mute_sound = new Sound();
var keyListener = new Object();
keyListener.onKeyDown = function()
{
   var keyCode = Key.getCode();
   var _loc0_;
   switch(keyCode)
   {
      case 32:
      case 80:
         if(quit_mc._visible || newLevel || gameOver || !frog_mc._visible || frog_mc.dead)
         {
            break;
         }
         _global.paused = !_global.paused;
         paused_mc._visible = paused;
         break;
      case 81:
         if(newLevel || gameOver || !frog_mc._visible || frog_mc.dead)
         {
            break;
         }
         var _temp_8 = quit_mc;
         _global.paused = _loc0_ = true;
         _temp_8._visible = _loc0_;
         break;
      case 78:
         if(quit_mc._visible)
         {
            quit_mc._visible = false;
            _global.paused = paused_mc._visible;
         }
         break;
      case 89:
         if(quit_mc._visible)
         {
            removeListeners();
            gotoAndStop("loaded");
         }
         break;
      case 77:
         if(mute_sound.getVolume() == 100)
         {
            mute_sound.setVolume(0);
            break;
         }
         mute_sound.setVolume(100);
   }
   if(quit_mc._visible || paused || !frog_mc._visible || frog_mc.dead || frog_mc.moving)
   {
      return undefined;
   }
   switch(keyCode)
   {
      case 38:
         with(frog_mc)
         {
            if(_y > FROG_TOP)
            {
               moving = true;
               dy = -1;
               _rotation = 0;
               if(girl)
               {
                  gotoAndStop("jumpGirl");
               }
               else
               {
                  gotoAndStop("jump");
               }
            }
         }
         break;
      case 40:
         with(frog_mc)
         {
            if(_y < FROG_BOTTOM)
            {
               moving = true;
               dy = 1;
               _rotation = 180;
               if(girl)
               {
                  gotoAndStop("jumpGirl");
               }
               else
               {
                  gotoAndStop("jump");
               }
            }
         }
         break;
      case 37:
         with(frog_mc)
         {
            if(_x > FROG_LEFT)
            {
               moving = true;
               dx = -1;
               _rotation = -90;
               if(girl)
               {
                  gotoAndStop("jumpGirl");
               }
               else
               {
                  gotoAndStop("jump");
               }
            }
         }
         break;
      case 39:
         with(frog_mc)
         {
            if(_x < FROG_RIGHT)
            {
               moving = true;
               dx = 1;
               _rotation = 90;
               if(girl)
               {
                  gotoAndStop("jumpGirl");
               }
               else
               {
                  gotoAndStop("jump");
               }
            }
         }
      default:
         return;
   }
};
removeListeners();
Key.addListener(keyListener);
