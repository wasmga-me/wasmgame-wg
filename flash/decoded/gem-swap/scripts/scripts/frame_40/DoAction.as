function InitScore()
{
   reset();
   clock.no();
   tally.score = 0;
   tally.play();
}
function UpdateBar()
{
   var _loc2_;
   var _loc3_;
   var _loc1_;
   if(!bonus)
   {
      if(mNeedDoBonus)
      {
         if(ready)
         {
            clock.no(true);
            doBonus();
         }
      }
      else
      {
         if(timed)
         {
            if(mTimerDelay > 0)
            {
               mTimerDelay--;
            }
            if(mTimerDelay == 0 && ready)
            {
               mBonusPenalty += 4 * mTimedPenaltyVel / 100;
               mTimedPenaltyVel += 4 * mTimedPenaltyAccel / 100;
            }
         }
         var aTotalBarLen = 100;
         if(timed)
         {
            _loc2_ = (score - prior - mBonusPenalty) * aTotalBarLen / 2 / (mNextQuakePoints - prior) + aTotalBarLen / 2;
         }
         else
         {
            _loc2_ = (score - prior - mBonusPenalty) * aTotalBarLen / (mNextQuakePoints - prior);
         }
         if(_loc2_ > aTotalBarLen)
         {
            _loc2_ = aTotalBarLen;
         }
         if(_loc2_ < 0)
         {
            _loc2_ = 0;
         }
         _loc3_ = false;
         _loc1_ = 0;
         while(_loc1_ < 2)
         {
            if(_loc2_ > stock)
            {
               _loc3_ = true;
               stock += 0.3;
            }
            else if(_loc2_ < stock)
            {
               stock -= 0.3;
            }
            _loc1_ = _loc1_ + 1;
         }
         if(stock >= 99)
         {
            stock = 99;
            mNeedDoBonus = true;
         }
         if(timed)
         {
            if(stock <= 0 && ready)
            {
               StartGameOverSequence();
               return;
            }
            if(!_loc3_)
            {
               var aWarningPeriod = stock * 16;
               if(aWarningPeriod < 80)
               {
                  aWarningPeriod = 80;
               }
               var aTimeNow = getTimer() / 10;
               if(aWarningPeriod <= 240 && aTimeNow - mLastWarningSound >= aWarningPeriod)
               {
                  warn.start(0);
                  mLastWarningSound = aTimeNow;
               }
               if(stock < 15)
               {
                  meter.play();
               }
            }
         }
         meter._xscale = stock;
      }
   }
}
function DoScoreBroadcast()
{
   DoJSCommand("pc_scorebroadcast","" + score);
}
function DoGameBreak(isGameOver)
{
   DoScoreBroadcast();
   var _loc3_ = !timed ? "untimed" : "timed";
   var _loc2_ = award;
   if(isGameOver)
   {
      DoJSCommand("pc_gameover","" + score);
      _loc2_ = _loc2_ + 1;
   }
   var _loc1_ = "" + _loc2_;
   if(isGameOver)
   {
      _loc1_ += ",GameOver";
   }
   _loc1_ = _loc1_ + "," + _loc3_;
   DoJSCommand("pc_gamebreak",_loc1_);
}
function doBonus()
{
   var _loc2_;
   var _loc1_;
   var _loc3_;
   if(!bulb.fill)
   {
      if(!bonus)
      {
         ready = false;
         bonusCount = getTimer();
         if(picks.length)
         {
            picks = [];
            grid.mark1.removeMovieClip();
            grid.mark2.removeMovieClip();
         }
         mark = clock.time;
         clock.mean = clock.time;
         spots = [];
         _loc2_ = 0;
         while(_loc2_ < 8)
         {
            _loc1_ = 0;
            while(_loc1_ < 8)
            {
               spots.push([_loc2_,_loc1_]);
               _loc1_ = _loc1_ + 1;
            }
            _loc2_ = _loc2_ + 1;
         }
         gifts = 10 + award;
         award++;
         if(gifts > 32)
         {
            gifts = 32;
         }
         value = award * multi * 10;
         score += gifts * value;
         tally.play();
         if(ScoreBroadcast == -1)
         {
            doReport(true);
         }
         meter._xscale = 100;
         meter.pulse = 8;
         meter.play();
         flash.pulse = 8;
         flash.play();
         if(!bulb.fill)
         {
            bulb.glee = 1;
         }
         bonus = true;
         aware.gotoAndStop("bonus");
      }
      else
      {
         var anElapsed = getTimer() - bonusCount;
         if(anElapsed < 225)
         {
            bulb.glee = 1;
         }
         else
         {
            bonusCount = getTimer();
            if(!gifts)
            {
               prior = score;
               stock = 0;
               combo = 1;
               moveClearCount = 0;
               last = score;
               bonus = false;
               aware.gotoAndStop("off");
               bulb.fill = true;
               RemoveMarkedGems();
               SetupLevelData();
               clock.go();
               DoGameBreak(false);
            }
            else
            {
               meter._xscale = 100;
               if(!spots.length)
               {
                  gifts = 0;
                  win4.start(0);
                  bulb.glee = 16;
               }
               else
               {
                  var s = random(spots.length);
                  var aCol = spots[s][0];
                  var aRow = spots[s][1];
                  spots.splice(s,1);
                  _loc3_ = base.attachMovie("gem","win" + gifts,10 + gifts);
                  _loc3_._x = aCol * offset + originx;
                  _loc3_._y = aRow * offset + originy;
                  _loc3_._xscale = _loc3_._yscale = 200;
                  _loc3_.gotoAndStop(_loc3_.z = board[aCol][aRow].z);
                  var aBomb = _loc3_.attachMovie("BonusBomb","BonusBomb" + gift,1 + gift);
                  aBomb.count = getTimer();
                  aBomb.growing = false;
                  var gem = board[aCol][aRow];
                  gem.remove = true;
                  gem._visible = false;
                  var p = base.attachMovie("pop","pop" + gifts,1000 + gifts);
                  p._x = _loc3_._x;
                  p._y = _loc3_._y;
                  p.score = value;
                  p.count = getTimer();
                  p._alpha = 100;
                  gifts--;
                  if(gifts)
                  {
                     bulb.glee = 1;
                     win1.start(0);
                  }
                  else
                  {
                     win4.start(0);
                     bulb.glee = 16;
                  }
               }
            }
         }
      }
   }
}
function doMode(v)
{
   if(pause)
   {
      gotoAndStop("game");
      return undefined;
   }
   if(ready)
   {
      timep = v != 1 ? true : false;
      if(okay)
      {
         doGame(true);
      }
      else
      {
         doPause(newgame);
      }
   }
}
function launchUpgradePage()
{
   if(!playing || ready)
   {
      DoJSCommand("CustomEvent","<gamedata><action1>upgrade</action1></gamedata>");
      if(playing && timed)
      {
         doPause(suspend);
      }
   }
}
function ButtonClicked(v)
{
   var _loc1_ = v;
   mnuc.start(0);
   if(_loc1_ == 1)
   {
      timep = timed;
      if(ready)
      {
         doPause(newgame);
      }
   }
   else if(_loc1_ == 2)
   {
      doMode(1);
   }
   else if(_loc1_ == 3)
   {
      doMode(2);
   }
   else if(_loc1_ == 5)
   {
      doReport();
   }
   else if(_loc1_ == 4)
   {
      if(hack)
      {
         if(Key.isDown(17))
         {
            if(Key.isDown(16))
            {
               StartGameOverSequence();
            }
            else
            {
               clock.no(true);
               prompt.say("PromptNoMoreMoves");
               aware.gotoAndStop("noMoreMoves");
               doFall();
            }
         }
         else if(Key.isDown(16))
         {
            if(score < mNextQuakePoint)
            {
               score = mNextQuakePoint;
            }
            else
            {
               score += 20000;
            }
            tally.play();
         }
         else
         {
            launchUpgradePage();
         }
      }
      else
      {
         launchUpgradePage();
      }
   }
}
function ShowGems(doShow)
{
   var _loc3_ = 0;
   var _loc1_;
   var _loc2_;
   while(_loc3_ < 8)
   {
      _loc1_ = 0;
      while(_loc1_ < 8)
      {
         _loc2_ = board[_loc3_][_loc1_];
         _loc2_._visible = doShow;
         _loc1_ = _loc1_ + 1;
      }
      _loc3_ = _loc3_ + 1;
   }
}
function doPause(modal)
{
   var _loc1_ = modal;
   if(_loc1_ == endgame)
   {
      mGameDuration = Math.floor((getTimer() - startTime) / 1000);
      if(REPORT == -1)
      {
         doReport(false);
      }
      if(LOGUSER && REPORT != 1)
      {
         DoJSCommand("GameEnd","<gamedata></gamedata>");
      }
      playing = false;
   }
   if(_loc1_ == null && alert == endgame && REPORT == 1 && LOGUSER)
   {
      DoJSCommand("GameEnd","<gamedata></gamedata>");
   }
   if(_loc1_)
   {
      if(timed)
      {
         ShowGems(false);
      }
      if(_loc1_ != endgame || UseInternalGameOverDialog)
      {
         _loc1_.view(true);
         alert = _loc1_;
      }
   }
   else
   {
      if(timed)
      {
         ShowGems(true);
      }
      alert = null;
   }
   if(pause && !_loc1_)
   {
      NewGameButton.SetEnabled(true);
      UpgradeButton.SetEnabled(true);
      help.frame(1);
      SimpleButton.SetEnabled(timed,2);
      TimedButton.SetEnabled(!timed,2);
      pause = false;
      clock.go();
      ready = true;
      if(!hints.length)
      {
         bulb.hint = 1;
      }
   }
   else
   {
      ready = false;
      clock.no(true);
      NewGameButton.SetEnabled(false);
      UpgradeButton.SetEnabled(false);
      help.frame(_loc1_ != assist ? 3 : 2);
      SimpleButton.SetEnabled(false);
      TimedButton.SetEnabled(false);
      pause = true;
   }
   if(okay)
   {
      ready = false;
      clock.no();
      doGame(true);
   }
}
function EnableButtons(enable)
{
   if(enable)
   {
      NewGameButton.SetEnabled(true);
      UpgradeButton.SetEnabled(true);
      help.frame(1);
      SimpleButton.SetEnabled(timed,2);
      TimedButton.SetEnabled(!timed,2);
   }
   else
   {
      NewGameButton.SetEnabled(false);
      UpgradeButton.SetEnabled(false);
      help.frame(modal != assist ? 3 : 2);
      SimpleButton.SetEnabled(false);
      TimedButton.SetEnabled(false);
   }
}
function doGame(done)
{
   var _loc3_;
   var _loc2_;
   var _loc1_;
   if(LOGUSER && !HaveCalledGameReady)
   {
      HaveCalledGameReady = true;
      var aMode = !timed ? "untimed" : "timed";
      var aParams = "<data><mode>" + aMode + "</mode></data>";
      DoJSCommand("GameReady",aParams);
      EnableButtons(false);
   }
   else
   {
      okay = false;
      ready = false;
      pause = false;
      timed = timep;
      EnableButtons(true);
      if(score == 0)
      {
         DoJSCommand("pc_gamestart",!timed ? "untimed" : "timed");
      }
      if(done)
      {
         var wasReset = false;
         if(playing)
         {
            wasReset = true;
            playing = false;
         }
         if(ShowAd && hadMove && random(100) < 75 && _framesloaded > 81)
         {
            ready = false;
            hadMove = false;
            gotoAndPlay(81);
            return;
         }
         InitScore();
         playing = true;
         bulb.lastScoreBroadcast = getTimer();
      }
      if(picks.length)
      {
         picks = [];
         grid.mark1.removeMovieClip();
         grid.mark2.removeMovieClip();
      }
      if(board[0][0])
      {
         _loc3_ = 0;
         while(_loc3_ < 8)
         {
            _loc2_ = 0;
            while(_loc2_ < 8)
            {
               board[_loc3_][_loc2_].removeMovieClip();
               _loc2_ = _loc2_ + 1;
            }
            _loc3_ = _loc3_ + 1;
         }
      }
      while(hasSets())
      {
         board = [];
         _loc3_ = 0;
         while(_loc3_ < 8)
         {
            board.push([]);
            _loc2_ = 0;
            while(_loc2_ < 8)
            {
               _loc1_ = new Object();
               _loc1_.x = _loc3_;
               _loc1_.y = _loc2_;
               _loc1_.z = random(types) + 1;
               board[_loc3_].push(_loc1_);
               _loc2_ = _loc2_ + 1;
            }
            _loc3_ = _loc3_ + 1;
         }
      }
      _loc3_ = 0;
      while(_loc3_ < 8)
      {
         _loc2_ = 0;
         while(_loc2_ < 8)
         {
            _loc1_ = base.grid.attachMovie("gem","gem" + _loc3_ + _loc2_,_loc3_ + _loc2_ * 8 + 200);
            _loc1_.x = _loc3_;
            _loc1_.y = _loc2_;
            _loc1_.z = board[_loc3_][_loc2_].z;
            _loc1_._x = _loc3_ * offset;
            _loc1_._y = _loc2_ * offset - 360;
            _loc1_.filly = 0;
            _loc1_.gotoAndStop(board[_loc3_][_loc2_].z);
            board[_loc3_][_loc2_] = _loc1_;
            _loc1_._visible = false;
            _loc1_.GemButton.useHandCursor = false;
            var aColor = new Color(_loc1_);
            var aTrans = new Object();
            aColor.setTransform(aTrans);
            _loc1_.colorTrans = aTrans;
            _loc1_.myColor = aColor;
            _loc2_ = _loc2_ + 1;
         }
         board[_loc3_].ease = 1;
         _loc3_ = _loc3_ + 1;
      }
      aware.gotoAndStop("off");
      doDrop();
   }
}
function doDrop()
{
   var _loc3_;
   var _loc1_;
   var _loc2_;
   if(!queue.length)
   {
      dropCount = 63;
      queue = [1];
      if(gong.getVolume())
      {
         gong.setVolume(50);
      }
      bulb.drop = true;
      _loc3_ = 0;
      while(_loc3_ < 8)
      {
         _loc1_ = 0;
         while(_loc1_ < 8)
         {
            _loc2_ = board[_loc3_][_loc1_];
            _loc2_._x = _loc3_ * offset;
            _loc2_._y = _loc1_ * offset;
            _loc2_._visible = false;
            _loc1_ = _loc1_ + 1;
         }
         _loc3_ = _loc3_ + 1;
      }
   }
   var moves = 0;
   var i = 0;
   while(i < 3)
   {
      if(dropCount >= 0)
      {
         var aRow = Math.floor(dropCount / 8);
         var aCol = 7 - Math.floor(dropCount % 8);
         if(!pause)
         {
            board[aCol][aRow]._visible = true;
         }
         dropCount--;
      }
      i++;
   }
   if(!shim)
   {
      shim = getTimer();
   }
   if(getTimer() - shim > 100)
   {
      gong.start(0);
      shim = getTimer();
   }
   if(dropCount < 0)
   {
      dropCount = 0;
      queue = [];
      qdrop = [];
      if(gong.getVolume())
      {
         gong.setVolume(100);
      }
      bulb.drop = false;
      hints = [];
      bulb.hint = 1;
      ready = true;
      clock.go();
   }
}
function doPick(w, x, y)
{
   var _loc1_ = w;
   var _loc2_;
   var _loc3_;
   if(ready)
   {
      if(_loc1_ == null)
      {
         if(x < 0 || y < 0 || x >= 8 || y >= 8)
         {
            return;
         }
         _loc1_ = board[x][y];
         if(_loc1_ == null)
         {
            return;
         }
      }
      if(picks.length == 2)
      {
         picks = [];
         grid.mark1.removeMovieClip();
         grid.mark2.removeMovieClip();
      }
      if(picks.length == 0)
      {
         slct.start(0);
      }
      if(picks.length == 1)
      {
         _loc2_ = Math.abs(x - picks[0].x) + Math.abs(_loc1_.y - picks[0].y);
         if(_loc2_ == 0 || _loc2_ > 1)
         {
            picks = [];
            grid.mark1.removeMovieClip();
            grid.mark2.removeMovieClip();
            bads.start(0);
            if(tell && !timed)
            {
               doPause(illegal);
               return;
            }
            return;
         }
      }
      picks.unshift(_loc1_);
      _loc3_ = base.grid.attachMovie("marker","mark" + picks.length,picks.length + 900);
      _loc3_._x = _loc1_._x;
      _loc3_._y = _loc1_._y;
      if(picks.length == 2)
      {
         ready = false;
         var z = picks[0].z;
         picks[0].z = picks[1].z;
         picks[1].z = z;
         if(hasSets())
         {
            hints = [];
            bulb.hint = 0;
            hadMove = true;
            doSwap(1);
         }
         else
         {
            doSwap(2);
         }
      }
   }
}
function hasSets()
{
   var _loc1_ = 0;
   var aLastType = -1;
   var _loc2_ = 0;
   var _loc3_;
   while(_loc2_ < 8)
   {
      _loc1_ = 1;
      _loc3_ = 0;
      while(_loc3_ < 7)
      {
         if(board[_loc3_][_loc2_].z == board[_loc3_ + 1][_loc2_].z)
         {
            _loc1_ = _loc1_ + 1;
            if(_loc1_ > 2)
            {
               return true;
            }
         }
         else
         {
            _loc1_ = 1;
         }
         _loc3_ = _loc3_ + 1;
      }
      _loc2_ = _loc2_ + 1;
   }
   _loc3_ = 0;
   while(_loc3_ < 8)
   {
      _loc1_ = 1;
      _loc2_ = 0;
      while(_loc2_ < 7)
      {
         if(board[_loc3_][_loc2_].z == board[_loc3_][_loc2_ + 1].z)
         {
            _loc1_ = _loc1_ + 1;
            if(_loc1_ > 2)
            {
               return true;
            }
         }
         else
         {
            _loc1_ = 1;
         }
         _loc2_ = _loc2_ + 1;
      }
      _loc3_ = _loc3_ + 1;
   }
   return false;
}
function doSwap(trips)
{
   if(trips)
   {
      swing = [2,3,5,8,8,5,3,2];
      swaps = [];
      swaps.push(picks[0].x - picks[1].x);
      swaps.push(picks[0].y - picks[1].y);
      swaps.push(0);
      swaps.push(trips);
   }
   bulb.swap = false;
   var _loc1_;
   var _loc2_;
   if(swaps[2] < offset)
   {
      _loc1_ = swing.pop();
      swaps[2] += _loc1_;
      picks[0]._x -= swaps[0] * _loc1_;
      picks[1]._x += swaps[0] * _loc1_;
      picks[0]._y -= swaps[1] * _loc1_;
      picks[1]._y += swaps[1] * _loc1_;
      bulb.swap = true;
   }
   else if(swaps[3] == 1)
   {
      picks[0]._x = picks[0].x * offset;
      picks[0]._y = picks[0].y * offset;
      picks[1]._x = picks[1].x * offset;
      picks[1]._y = picks[1].y * offset;
      picks[0].gotoAndStop(picks[0].z);
      picks[1].gotoAndStop(picks[1].z);
      grid.mark1.removeMovieClip();
      grid.mark2.removeMovieClip();
      swaps = [];
      doKill();
   }
   else if(swaps[3] == 2)
   {
      if(tell && !timed)
      {
         doPause(illegal);
      }
      swing = [2,3,5,8,8,5,3,2];
      swaps[0] *= -1;
      swaps[1] *= -1;
      swaps[2] = 0;
      swaps[3] = 3;
      picks[0].swapDepths(picks[1]);
      bads.start(0);
      bulb.swap = true;
   }
   else if(swaps[3] > 2)
   {
      grid.mark1.removeMovieClip();
      grid.mark2.removeMovieClip();
      _loc2_ = picks[0].z;
      picks[0].z = picks[1].z;
      picks[1].z = _loc2_;
      picks = [];
      swaps = [];
      ready = !pause ? true : false;
   }
}
function RemoveMarkedGems()
{
   var _loc2_;
   var col;
   var keepCount;
   var removeCount;
   var _loc3_;
   var _loc1_;
   var moveAmount;
   col = 0;
   while(col < 8)
   {
      removeCount = 8;
      keepCount = 0;
      _loc2_ = 7;
      while(_loc2_ >= 0)
      {
         _loc1_ = board[col][_loc2_];
         if(!_loc1_.remove)
         {
            keepCount++;
            removeCount--;
            if(removeCount != _loc2_)
            {
               _loc3_ = board[col][removeCount];
               _loc3_.gotoAndStop(_loc3_.z = _loc1_.z);
               _loc3_._y = _loc1_._y;
               _loc3_.fally = _loc1_._y;
               _loc3_._visible = true;
            }
         }
         else
         {
            _loc1_.remove = false;
         }
         _loc2_ = _loc2_ - 1;
      }
      moveAmount = offset * removeCount;
      _loc2_ = 0;
      while(_loc2_ < removeCount)
      {
         _loc1_ = board[col][_loc2_];
         _loc1_._y -= moveAmount;
         _loc1_.fally = _loc1_._y;
         _loc1_._visible = false;
         _loc1_.gotoAndStop(_loc1_.z = random(types) + 1);
         _loc2_ = _loc2_ + 1;
      }
      col++;
   }
}
function doKill()
{
   var aFoundCount = 0;
   var aCumSetX = 0;
   var aCumSetY = 0;
   var aBiggestSet = 0;
   var aRemoveGemCount = 0;
   var i;
   var i1;
   var i2;
   var aBomb;
   i = 0;
   var _loc3_;
   var _loc2_;
   var _loc1_;
   while(i < 2)
   {
      i1 = 0;
      while(i1 < 8)
      {
         _loc3_ = 0;
         var aLastType = -1;
         var aFirstMatchRow = 0;
         var aFirstMatchCol = 0;
         i2 = 0;
         while(i2 < 8)
         {
            var aCol;
            var aRow;
            if(i == 0)
            {
               aCol = i1;
               aRow = i2;
            }
            else
            {
               aCol = i2;
               aRow = i1;
            }
            var pieceMatch = false;
            var aPiece = board[aCol][aRow];
            if(aPiece.z == aLastType)
            {
               pieceMatch = true;
               _loc3_ = _loc3_ + 1;
            }
            if(!pieceMatch || i2 == 7)
            {
               if(_loc3_ >= 3)
               {
                  aFoundCount++;
                  var aTotalX = 0;
                  var aTotalY = 0;
                  var aMarkRow;
                  var aMarkCol;
                  aMarkRow = aFirstMatchRow;
                  while(aMarkRow <= aRow)
                  {
                     aMarkCol = aFirstMatchCol;
                     while(aMarkCol <= aCol)
                     {
                        _loc2_ = board[aMarkCol][aMarkRow];
                        if(_loc2_.z == aLastType)
                        {
                           aTotalX += _loc2_.x * offset + originx;
                           aTotalY += _loc2_.y * offset + originy;
                           if(!_loc2_.remove)
                           {
                              _loc2_.remove = true;
                              aRemoveGemCount++;
                              aBomb = base.grid.attachMovie("gem","win" + aRemoveGemCount,10 + aRemoveGemCount);
                              aBomb._x = _loc2_.x * offset;
                              aBomb._y = _loc2_.y * offset;
                              aBomb.gotoAndStop(_loc2_.z);
                              aBomb._xscale = 100 + combo * 10;
                              aBomb._yscale = 100 + combo * 10;
                              var aBomb2 = aBomb.attachMovie("bomb","bomb",1);
                              aBomb2.count = getTimer();
                           }
                        }
                        aMarkCol++;
                     }
                     aMarkRow++;
                  }
                  var anAvgX = aTotalX / _loc3_;
                  var anAvgY = aTotalY / _loc3_;
                  aCumSetX += anAvgX;
                  aCumSetY += anAvgY;
                  moveClearCount++;
                  _loc1_ = 10;
                  if(moveClearCount == 1)
                  {
                     _loc1_ += 0;
                  }
                  else if(moveClearCount == 2)
                  {
                     _loc1_ += 10;
                  }
                  else if(moveClearCount == 3)
                  {
                     _loc1_ += 20;
                  }
                  else if(moveClearCount == 4)
                  {
                     _loc1_ += 30;
                  }
                  else if(moveClearCount == 5)
                  {
                     _loc1_ += 50;
                  }
                  else if(moveClearCount == 6)
                  {
                     _loc1_ += 70;
                  }
                  else if(moveClearCount == 7)
                  {
                     _loc1_ += 100;
                  }
                  else if(moveClearCount == 8)
                  {
                     _loc1_ += 150;
                  }
                  else
                  {
                     _loc1_ += 10;
                  }
                  if(_loc3_ > 3)
                  {
                     _loc1_ += (_loc3_ - 3) * 10;
                  }
                  if(_loc3_ > 5)
                  {
                     _loc1_ += (_loc3_ - 5) * 10;
                  }
                  _loc1_ = Math.floor(_loc1_ * mPointMultiplier);
                  var p = base.attachMovie("pop","pop" + moveClearCount,1000 + moveClearCount);
                  p._x = anAvgX;
                  p._y = anAvgY;
                  p._alpha = 100;
                  p.count = getTimer();
                  p.score = _loc1_;
                  score += _loc1_;
                  mass += _loc3_;
                  if(_loc3_ > aBiggestSet)
                  {
                     aBiggestSet = _loc3_;
                  }
               }
               aLastType = aPiece.z;
               _loc3_ = 1;
               aFirstMatchCol = aCol;
               aFirstMatchRow = aRow;
            }
            i2++;
         }
         i1++;
      }
      i++;
   }
   RemoveMarkedGems();
   if(aFoundCount > 0)
   {
      mark = clock.time;
      if(tell)
      {
         tell--;
      }
      if(timed)
      {
         meter.play();
      }
      var aNumMinutes = (getTimer() - startTime) / 60000;
      best = best >= score - last ? best : score - last;
      rate = Math.floor(mass / aNumMinutes * 10) / 10;
      if(aBiggestSet > long)
      {
         long = aBiggestSet;
      }
      prompt.say(score - last);
      combo++;
      tally.play();
      if(aBiggestSet == 3)
      {
         gset.start(0);
      }
      else
      {
         gbig.start(0);
      }
      if(combo > 6)
      {
         win5.start(0);
      }
      else if(combo > 5)
      {
         win4.start(0);
      }
      else if(combo > 4)
      {
         win3.start(0);
      }
      else if(combo > 3)
      {
         win2.start(0);
      }
      else if(combo > 2)
      {
         win1.start(0);
      }
      if(aFoundCount > 1)
      {
         mult.start(0);
      }
      bulb.fill = true;
      if(ScoreBroadcast == -1)
      {
         doReport(true);
      }
   }
}
function doFill()
{
   var _loc2_;
   var _loc1_;
   var _loc3_;
   if(!win0)
   {
      var moves = 0;
      if(fillCount == 0)
      {
         fillCount = getTimer();
      }
      else
      {
         var anElapsed = getTimer() - fillCount;
         if(anElapsed >= 150)
         {
            var aMoveAmount = anElapsed * anElapsed / 2000;
            var col = 0;
            while(col < 8)
            {
               if(board[col][0]._y < 0)
               {
                  _loc2_ = 0;
                  while(_loc2_ < 8)
                  {
                     _loc1_ = board[col][_loc2_];
                     _loc3_ = _loc2_ * offset;
                     var mov = aMoveAmount;
                     if(_loc1_._y != _loc3_)
                     {
                        moves++;
                        if(!_loc1_._visible && _loc1_._y > (- offset) * 2)
                        {
                           _loc1_._visible = true;
                        }
                        _loc1_._y = _loc1_.fally + mov;
                        if(_loc1_._y >= _loc3_)
                        {
                           _loc1_._y = _loc3_;
                           _loc1_._visible = true;
                           if(!shim)
                           {
                              shim = getTimer();
                           }
                           if(getTimer() - shim > 100)
                           {
                              gong.start(0);
                              shim = getTimer();
                           }
                        }
                     }
                     _loc2_ = _loc2_ + 1;
                  }
               }
               col++;
            }
            if(!moves)
            {
               fillCount = 0;
               bulb.fill = false;
               if(hasSets())
               {
                  doKill();
               }
               else if(bonus)
               {
                  doBonus();
               }
               else
               {
                  combo = 1;
                  moveClearCount = 0;
                  last = score;
                  ready = true;
                  hints = [];
                  bulb.hint = 1;
               }
            }
         }
      }
   }
}
function doHint(theCheckRow)
{
   var _loc2_;
   var _loc1_;
   var _loc3_;
   if(!ready)
   {
      hints = [];
      bulb.hint = 1;
   }
   else if(!(theCheckRow < 0 || theCheckRow > 7))
   {
      if(theCheckRow == 0)
      {
         hints = [];
      }
      var aTimeNow = getTimer();
      var aSwapArray;
      var aSwapIdx;
      var aSwapCol;
      var aSwapPiece;
      var aLeftCol;
      var aRightCol;
      var aTopRow;
      var aBottomRow;
      aSwapArray = [[1,0],[0,1],[-1,0],[0,-1]];
      _loc2_ = theCheckRow;
      _loc1_ = 0;
      while(_loc1_ < 8)
      {
         aSwapIdx = 0;
         while(aSwapIdx < 4)
         {
            aSwapCol = _loc1_ + aSwapArray[aSwapIdx][0];
            _loc3_ = _loc2_ + aSwapArray[aSwapIdx][1];
            if(aSwapCol > -1 && aSwapCol < 8 && _loc3_ > -1 && _loc3_ < 8)
            {
               aSwapPiece = board[_loc1_][_loc2_].z;
               board[_loc1_][_loc2_].z = board[aSwapCol][_loc3_].z;
               board[aSwapCol][_loc3_].z = aSwapPiece;
               aLeftCol = _loc1_;
               aRightCol = _loc1_;
               while(aLeftCol > 0 && board[_loc1_][_loc2_].z == board[aLeftCol - 1][_loc2_].z)
               {
                  aLeftCol--;
               }
               while(aRightCol < 7 && board[_loc1_][_loc2_].z == board[aRightCol + 1][_loc2_].z)
               {
                  aRightCol++;
               }
               aTopRow = _loc2_;
               aBottomRow = _loc2_;
               while(aTopRow > 0 && board[_loc1_][_loc2_].z == board[_loc1_][aTopRow - 1].z)
               {
                  aTopRow--;
               }
               while(aBottomRow < 7 && board[_loc1_][_loc2_].z == board[_loc1_][aBottomRow + 1].z)
               {
                  aBottomRow++;
               }
               aSwapPiece = board[_loc1_][_loc2_].z;
               board[_loc1_][_loc2_].z = board[aSwapCol][_loc3_].z;
               board[aSwapCol][_loc3_].z = aSwapPiece;
               if(aRightCol - aLeftCol >= 2 || aBottomRow - aTopRow >= 2)
               {
                  hints = [_loc1_,_loc2_,aSwapCol,_loc3_];
                  aSwapIdx = 4;
                  _loc1_ = 8;
                  _loc2_ = 8;
               }
            }
            aSwapIdx++;
         }
         _loc1_ = _loc1_ + 1;
      }
      if(_loc2_ >= 7)
      {
         var anElapsed = getTimer() - aTimeNow;
         if(!hints.length)
         {
            if(timed)
            {
               clock.no(true);
               prompt.say("PromptNoMoreMoves");
               aware.gotoAndStop("noMoreMoves");
               doFall();
            }
            else
            {
               StartGameOverSequence();
            }
         }
      }
   }
}
function StartGameOverSequence()
{
   ready = false;
   clock.no();
   if(picks.length)
   {
      picks = [];
      grid.mark1.removeMovieClip();
      grid.mark2.removeMovieClip();
   }
   if(timed)
   {
      prompt.say("PromptTimeIsUp");
      aware.gotoAndStop("timeIsUp");
   }
   else
   {
      prompt.say("PromptNoMoreMoves");
      aware.gotoAndStop("noMoreMoves");
   }
   bulb.gameOver = true;
   gameOverCount = 0;
   gameOverCount2 = 0;
   preover.start(0);
}
function doGameOver()
{
   var _loc1_;
   var _loc2_;
   var _loc3_;
   if(gameOverCount2 == 0)
   {
      var i = 0;
      while(i < 3)
      {
         _loc1_ = false;
         if(gameOverCount < 64)
         {
            var aRow = 7 - Math.floor(gameOverCount / 8);
            var aCol = Math.floor(gameOverCount % 8);
            _loc2_ = board[aCol][aRow];
            _loc3_ = _loc2_.colorTrans;
            _loc3_.rb = 200;
            _loc3_.gb = 100;
            _loc3_.bb = 100;
            _loc2_.myColor.setTransform(_loc3_);
            _loc1_ = true;
         }
         gameOverCount++;
         if(!_loc1_)
         {
            gameOverCount2++;
            gameOverCount = 64;
            break;
         }
         i++;
      }
   }
   else if(gameOverCount2 == 1)
   {
      var i = 0;
      while(i < 5)
      {
         gameOverCount--;
         _loc1_ = false;
         if(gameOverCount < -10 && gameOverCount >= -74)
         {
            var aRow = 7 - Math.floor((gameOverCount + 74) / 8);
            var aCol = Math.floor((gameOverCount + 74) % 8);
            _loc2_ = board[aCol][aRow];
            _loc2_._visible = false;
            _loc1_ = true;
         }
         if(gameOverCount < 16 && gameOverCount >= -48)
         {
            var aRow = 7 - Math.floor((gameOverCount + 48) / 8);
            var aCol = Math.floor((gameOverCount + 48) % 8);
            _loc2_ = board[aCol][aRow];
            _loc2_._xscale = _loc2_._yscale = 75;
            _loc3_ = _loc2_.colorTrans;
            _loc3_.rb = -255;
            _loc3_.gb = -255;
            _loc3_.bb = -255;
            _loc2_.myColor.setTransform(_loc3_);
            _loc1_ = true;
         }
         if(gameOverCount < 40 && gameOverCount >= -24)
         {
            var aRow = 7 - Math.floor((gameOverCount + 24) / 8);
            var aCol = Math.floor((gameOverCount + 24) % 8);
            _loc2_ = board[aCol][aRow];
            _loc3_ = _loc2_.colorTrans;
            _loc2_._xscale = _loc2_._yscale = 100;
            _loc3_.ra = 100;
            _loc3_.ga = 100;
            _loc3_.ba = 100;
            _loc3_.rb = -128;
            _loc3_.gb = -255;
            _loc3_.bb = -255;
            _loc2_.myColor.setTransform(_loc3_);
            _loc1_ = true;
         }
         if(gameOverCount >= 0)
         {
            var aRow = 7 - Math.floor(gameOverCount / 8);
            var aCol = Math.floor(gameOverCount % 8);
            _loc2_ = board[aCol][aRow];
            _loc3_ = _loc2_.colorTrans;
            _loc3_.rb = 200;
            _loc3_.gb = 200;
            _loc3_.bb = 200;
            _loc2_.myColor.setTransform(_loc3_);
            _loc2_._xscale = _loc2_._yscale = 125;
            _loc1_ = true;
         }
         if(!_loc1_)
         {
            gameOverCount = 0;
            gameOverCount2 = getTimer();
            if(gameOverCount2 < 10)
            {
               gameOverCount2 = 10;
            }
            break;
         }
         i++;
      }
   }
   else
   {
      var anElapsed = getTimer() - gameOverCount2;
      if(gameOverCount == 0 && anElapsed > 250)
      {
         over.start(0);
         aware.gotoAndStop("gameOver");
         clock.no();
         meter._xscale = 0;
         gameOverCount++;
      }
      else if(UseInternalGameOverDialog && anElapsed > 500 || !UseInternalGameOverDialog && anElapsed > 2000)
      {
         doPause(endgame);
         bulb.gameOver = false;
      }
   }
}
function ShowHint()
{
   var _loc1_;
   if(hints.length >= 4 && !pause)
   {
      _loc1_ = base.grid.attachMovie("hintSparkle","HintSpark1",902);
      _loc1_._x = hints[2] * offset;
      _loc1_._y = hints[3] * offset - 12;
   }
}
function doFall()
{
   if(!qdrop.length)
   {
      ready = false;
      queue = [0,1,2,3,4,5,6,7];
      var i = random(queue.length);
      qdrop.push(queue[i]);
      queue.splice(i,1);
      if(gong.getVolume())
      {
         gong.setVolume(50);
      }
      bulb.fall = true;
   }
   var moves = 0;
   var i = 0;
   var _loc3_;
   var _loc1_;
   var _loc2_;
   while(i < qdrop.length)
   {
      _loc3_ = qdrop[i];
      board[_loc3_].ease += 0.2;
      _loc1_ = 0;
      while(_loc1_ < board[_loc3_].length)
      {
         _loc2_ = board[_loc3_][_loc1_];
         if(_loc2_._visible)
         {
            _loc2_._y += (qrate + _loc1_) * board[_loc3_].ease;
            moves++;
            if(_loc2_._y > offset * 9)
            {
               _loc2_._visible = false;
            }
         }
         _loc1_ = _loc1_ + 1;
      }
      i++;
   }
   if(!board[qdrop[qdrop.length - 1]][4]._visible)
   {
      var i = random(queue.length);
      qdrop.push(queue[i]);
      queue.splice(i,1);
   }
   if(!moves)
   {
      queue = [];
      qdrop = [];
      if(gong.getVolume())
      {
         gong.setVolume(100);
      }
      bulb.fall = false;
      doGame();
   }
}
function doTally(who)
{
   scores.push({player:who,local:1,score:score,mode:(!timed ? 0 : 1),time:time,rate:rate});
   scores.sortOn(score);
}
function doReport(broadcast)
{
   scoreString = "";
   var _loc1_ = !mGameDuration ? Math.floor((getTimer() - startTime) / 1000) : mGameDuration;
   rate = Math.floor(mass / (_loc1_ / 60) * 10) / 10;
   scoreString += "<game>";
   scoreString += "<score>" + score + "</score>";
   scoreString += "<mode>" + (!timed ? "untimed" : "timed") + "</mode>";
   scoreString += "<time>" + _loc1_ + "</time>";
   scoreString += "<rate>" + rate + "</rate>";
   scoreString += "<long>" + long + "</long>";
   scoreString += "<best>" + best + "</best>";
   scoreString += "</game>";
   if(ONLINE)
   {
      if(broadcast)
      {
         DoJSCommand("ScoreBroadcast",scoreString);
      }
      else
      {
         DoJSCommand("ScoreSubmit",scoreString);
      }
   }
}
gotoAndStop("game");
