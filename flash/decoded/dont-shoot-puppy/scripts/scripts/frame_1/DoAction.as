function changefront(level)
{
   switch(level)
   {
      case 2:
         _global.speed = 1;
         break;
      case 3:
         Popup._x = 94;
         popuptemp = Math.random() * popuplist.length;
         popuptemp = Math.round(popuptemp) - 1;
         Popup.PopupText.text = popuplist[popuptemp];
         break;
      case 4:
         _global.hesit = 15;
         break;
      case 8:
         SkipButton._alpha = 100;
         break;
      case 9:
         _root.Hammer._visible = true;
         Mouse.hide();
         _root.Puppy.onEnterFrame = function()
         {
            _root.Hammer._x = _root._xmouse;
            _root.Hammer._y = _root._ymouse;
         };
         break;
      case 10:
         _global.speed = 0.6;
         _root.Blackout._alpha = 100;
         _root.Blackout.swapDepths(1000);
         Mouse.hide();
         break;
      case 14:
         _global.speed = 0.8;
      default:
         return;
   }
}
function changeback(level)
{
   switch(level)
   {
      case 2:
         _global.speed = 1;
         break;
      case 3:
         Popup._visible = false;
         break;
      case 4:
         _global.speed = 0.8;
         _global.hesit = 5;
         if(_global.level == 4)
         {
            Sign._visible = false;
            SufferSign._visible = true;
         }
         break;
      case 5:
         SufferSign._visible = false;
         Sign._visible = true;
         _global.speed = 0.8;
         break;
      case 7:
         Puppy._y = 239.7;
         Puppy._height *= 0.5;
         Puppy._width *= 0.5;
         _global.speed = 0.5;
         break;
      case 8:
         Puppy._y = 227.7;
         Puppy._height *= 2;
         Puppy._width *= 2;
         SkipButton._alpha = 0;
         _global.speed = 0.8;
         Nail._alpha = 100;
         break;
      case 9:
         Hammer._visible = false;
         Mouse.show();
         Nail._alpha = 0;
         break;
      case 10:
         _global.speed = 0.8;
         _root.Blackout._alpha = 0;
         _root.Blackout.swapDepths(0);
         Mouse.show();
         GunMain._x = 500.4;
         break;
      case 11:
         GunMain._x = 309.4;
         break;
      case 15:
         _global.level = 16;
         _global.timespent = Math.floor((getTimer() - _global.startTimer) / 1000);
         gotoAndStop("end");
      default:
         return;
   }
}
stop();
if(_global.highscore == undefined)
{
   _global.highscore = 0;
}
_root.Sign.gotoAndPlay("happy");
_root.DreamPuppy._alpha = 0;
_global.startTimer = getTimer();
_global.dream = 0;
_global.shooting = 0;
_global.counter = 0;
_global.speed = 2;
_global.level = 1;
_global.hesit = 5;
_global.asleep = 0;
_global.donedist = -30;
_root.Blackout._alpha = 0;
SufferSign._visible = false;
Hammer._visible = false;
Countdown._visible = false;
popuplist = ["It rubs the lotion on its skin, or else it gets the hose again.","Refer 100,000 friends and get a free iPod.","Wasting your time with style.","Secret bonus for players with over 100 on our \'Click Once a Minute\' Game!","Now with more \'R\'s and less trans fat!","Have you found the key that works?"];
