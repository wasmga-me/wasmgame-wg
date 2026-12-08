onClipEvent(enterFrame){
   if(hint)
   {
      hint++;
      if(hint >= 20)
      {
         base.doHint(hint - 20);
         if(hint >= 27 || base.hints.length > 0)
         {
            hint = 0;
         }
      }
   }
   if(base.ScoreBroadcast > 0 && (getTimer() - lastScoreBroadcast) / 1000 > base.ScoreBroadcast && _parent.playing)
   {
      lastScoreBroadcast = getTimer();
      base.doReport(true);
      base.DoScoreBroadcast();
   }
   if(base.ready && !base.pause && base.requestPause)
   {
      base.doPause(base.suspend);
      base.requestPause = false;
   }
   else if(base.pause && base.alert == base.suspend && base.requestResume)
   {
      base.suspend.view(true);
      base.requestResume = false;
   }
   if(gameOver)
   {
      base.doGameOver();
   }
   if(glee)
   {
      glee--;
      if(!glee)
      {
         glee = 0;
         base.doBonus();
      }
   }
   if(drop)
   {
      used++;
      base.doDrop();
   }
   if(fall)
   {
      used++;
      base.doFall();
   }
   if(fill)
   {
      used++;
      base.doFill();
   }
   if(swap)
   {
      used++;
      base.doSwap();
   }
   if(used)
   {
      used = 0;
      updateAfterEvent();
   }
}
