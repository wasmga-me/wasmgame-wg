onClipEvent(unload){
   if(inst != true)
   {
      var i = 0;
      while(i < numInstances)
      {
         removeMovieClip(eval("_parent.cross" + i));
         i++;
      }
   }
}
