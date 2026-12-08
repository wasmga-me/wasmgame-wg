onClipEvent(unload){
   if(inst != true)
   {
      var i = 0;
      while(i < 8)
      {
         removeMovieClip(eval("_parent.cloud" + i));
         i++;
      }
   }
}
