onClipEvent(enterFrame){
   if(Key.isDown(32) or Key.isDown(13))
   {
      _parent.gotoAndStop("game");
   }
}
