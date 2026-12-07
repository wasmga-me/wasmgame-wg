on(release){
   if(_root.index)
   {
      _root.index = false;
      this.gotoAndStop(2);
   }
   else
   {
      _root.index = true;
      this.gotoAndStop(1);
   }
}
