on(release){
   if(_root.critical)
   {
      _root.critical = false;
      this.gotoAndStop(2);
   }
   else
   {
      _root.critical = true;
      this.gotoAndStop(1);
   }
}
