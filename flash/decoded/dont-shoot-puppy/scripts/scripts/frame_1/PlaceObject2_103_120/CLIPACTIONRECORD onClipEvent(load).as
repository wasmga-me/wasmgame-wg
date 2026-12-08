onClipEvent(load){
   function killswitch()
   {
      clearInterval(_global.pupstarttime);
      clearInterval(_global.countdowntime);
      Countdown._visible = false;
      if(_global.counter == 1)
      {
         if(_global.shooting == 0)
         {
            _root.GunMain.gotoAndPlay("shoot");
            _global.shooting = 1;
         }
         if(_X < 275)
         {
            _global.counter = 2;
            clearInterval(_global.pupstoptime);
            clearInterval(_global.pupslowtime);
            clearInterval(_global.pupsleeptime);
            clearInterval(_global.countdowntime);
            clearInterval(_global.markonetime);
            gotoAndStop("die");
            play();
            _root.SleepyZ.stop();
            _root.SleepyZ._alpha = 0;
            _root.DreamPuppy.stop();
            _root.DreamPuppy._x = 127;
            _root.DreamPuppy._alpha = 0;
            _root.DreamPuppy2.stop();
            _root.DreamPuppy2._x = 530;
            _root.Countdown._alpha = 0;
            _root.Sign.gotoAndStop("sad");
            _global.timespent = Math.floor((getTimer() - _global.startTimer) / 1000);
         }
      }
   }
   keyListener = new Object();
   keyListener.onKeyDown = function()
   {
      killswitch();
   };
   Key.addListener(keyListener);
   mouseListener = new Object();
   mouseListener.onMouseMove = function()
   {
      killswitch();
   };
   mouseListener.onMouseDown = function()
   {
      killswitch();
   };
   Mouse.addListener(mouseListener);
}
