percentloaded1 = int(100 / _totalframes * _framesloaded);
percentloaded = "(" + percentloaded1 + "%)";
tellTarget("/loader")
{
   gotoAndStop(eval("_level0:percentloaded1"));
}
ifFrameLoaded(_totalframes + 0)
{
   gotoAndStop(8);
}
