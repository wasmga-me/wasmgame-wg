onClipEvent(enterFrame){
   if(_root._currentframe != 5)
   {
      if(Key.isDown(32) and nodbl != true and _global.gpause != true)
      {
         nodbl = true;
         gotoAndPlay(_currentframe + 1);
      }
      if(!Key.isDown(32))
      {
         nodbl = false;
      }
   }
}
