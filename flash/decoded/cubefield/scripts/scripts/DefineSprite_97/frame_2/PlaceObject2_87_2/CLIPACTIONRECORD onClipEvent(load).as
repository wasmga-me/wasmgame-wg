onClipEvent(load){
   function reset()
   {
      _xscale = _yscale = 40 + Math.random() * 30;
      _Y = -140 - Math.random() * 170;
   }
   numInstances = 20;
   if(inst != true)
   {
      var i = 0;
      while(i < numInstances)
      {
         duplicateMovieClip(this,"cross" + i,16384 + i);
         var newCross = eval("_parent.cross" + i);
         newCross.inst = true;
         i++;
      }
   }
   else
   {
      reset();
      _X = Math.random() * 600 - 300;
   }
}
