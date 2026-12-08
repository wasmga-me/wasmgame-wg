onClipEvent(enterFrame){
   if(Key.isDown(13) and noentdbl != true)
   {
      noentdbl = true;
      _root.gotoAndPlay(4);
   }
   if(!Key.isDown(13))
   {
      noentdbl = false;
   }
}
