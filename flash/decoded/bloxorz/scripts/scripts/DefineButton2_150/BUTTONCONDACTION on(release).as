on(release){
   if(_parent.muting)
   {
      _parent.muting = false;
      _parent.mine.setVolume(100);
      _parent.bc.gotoAndPlay(4);
   }
   else
   {
      _parent.muting = true;
      _parent.mine.setVolume(0);
   }
}
