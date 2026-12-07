on(press){
   if(this["on"])
   {
      _root.g_sound.setVolume(0);
   }
   else
   {
      _root.g_sound.setVolume(100);
   }
   this["on"] = !this["on"];
   gotoAndStop(1);
}
