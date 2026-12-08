on(release){
   if(Key.isDown(16) && _parent.hack)
   {
      _parent.gotoAndStop("dbug");
   }
   else if(_parent.ready)
   {
      _parent.mnuc.start(0);
      _parent.doPause(_parent.assist);
   }
}
