stop();
if(_global.counter == 1)
{
   _root.changeback(_global.level);
   _global.level += 1;
}
else
{
   _root.gotoAndStop("end");
}
this._x = 227.3;
_root.GunMain.gotoAndStop("stop");
_root.Sign.gotoAndStop("happy");
_global.counter = 0;
_root.LevelText.text = "Level " + _global.level;
_root.StartButton._visible = true;
