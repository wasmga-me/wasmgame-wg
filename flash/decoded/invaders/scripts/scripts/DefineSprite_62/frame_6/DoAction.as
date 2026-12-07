if(_visible)
{
   if(_root.paused)
   {
      gotoAndPlay(5);
   }
   else
   {
      _Y = _Y + 32;
      gotoAndPlay(2);
   }
}
else
{
   gotoAndStop(1);
}
