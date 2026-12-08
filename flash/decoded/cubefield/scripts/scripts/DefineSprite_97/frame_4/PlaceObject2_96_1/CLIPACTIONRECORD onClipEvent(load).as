onClipEvent(load){
   function resetSize()
   {
      _xscale = _yscale = 20 + Math.random() * 30;
      speed = _xscale * 0.04;
   }
   if(inst != true)
   {
      var i = 0;
      while(i < 8)
      {
         duplicateMovieClip(this,"cloud" + i,16384 + (i + 1));
         var m = eval("_parent.cloud" + i);
         m.inst = true;
         m.gotoAndStop(i % 4 + 1);
         i++;
      }
   }
   else
   {
      _X = Math.random() * 1800 - 450;
      _Y = -200 - Math.random() * 50;
      halfWidth = _width / 2;
      resetSize();
   }
}
