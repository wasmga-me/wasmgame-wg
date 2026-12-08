on(release){
   function pupstop()
   {
      clearInterval(_global.pupstoptime);
      _root.Puppy.gotoAndPlay("startwalk");
      StartButton._visible = false;
   }
   function countdown()
   {
      _global.sec -= 1;
      Countdown.text = _global.sec;
      if(_global.sec == 0)
      {
         Countdown._visible = false;
         clearInterval(_global.countdowntime);
         _root.Puppy.gotoAndPlay("startwalk");
         StartButton._visible = false;
      }
   }
   function pupslow()
   {
      if(_root.Puppy._x < 30)
      {
         clearInterval(_global.pupslowtime);
         _global.speed = 0.8;
      }
      else
      {
         _global.speed = _root.Puppy._x / 600;
      }
   }
   function pupsleep()
   {
      clearInterval(_global.pupsleeptime);
      _global.asleep = 1;
   }
   if(_global.counter == 0)
   {
      _root.changefront(_global.level);
      switch(_global.level)
      {
         case 6:
            _root.Puppy.gotoAndPlay("startball");
            break;
         case 7:
            _root.Puppy.gotoAndPlay("startballover");
            break;
         case 9:
            _global.pupstoptime = setInterval(pupstop,10000);
            break;
         case 12:
            _global.pupstoptime = setInterval(pupstop,7000);
            break;
         case 13:
            var time = new Date();
            _global.sec = time.getSeconds();
            if(_global.sec == 0)
            {
               _root.Puppy.gotoAndPlay("startwalk");
               StartButton._visible = false;
               break;
            }
            Countdown._visible = true;
            Countdown.text = _global.sec;
            _global.countdowntime = setInterval(countdown,500);
            break;
         case 14:
            _global.pupsleeptime = setInterval(pupsleep,1500);
            _root.Puppy.gotoAndPlay("startwalk");
            break;
         case 15:
            _global.pupslowtime = setInterval(pupslow,500);
            _root.Puppy.gotoAndPlay("startwalk");
            break;
         default:
            _root.Puppy.gotoAndPlay("startwalk");
      }
      _global.counter = 1;
      if(_global.level != 12)
      {
         StartButton._visible = false;
      }
   }
}
