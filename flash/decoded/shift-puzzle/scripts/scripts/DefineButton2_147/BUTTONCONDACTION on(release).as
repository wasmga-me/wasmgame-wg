on(release){
   if(_root.musicOn == true)
   {
      _root.musicOn = false;
      stopAllSounds();
   }
   else
   {
      _root.musicOn = true;
      _root.musicBox.gotoAndStop(2);
   }
}
