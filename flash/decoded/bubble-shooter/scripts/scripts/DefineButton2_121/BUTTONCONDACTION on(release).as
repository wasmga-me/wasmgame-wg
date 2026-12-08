on(release){
   var i;
   _parent.SDButton();
   i = _parent.vSC + _parent.vBonus;
   if(0 < i && _parent.TOPS[9] < i)
   {
      _parent.vCC = _parent.cmShowName;
      removeMovieClip("");
   }
   else
   {
      _parent.vDialog = false;
      _parent.Start(true);
      removeMovieClip("");
   }
}
