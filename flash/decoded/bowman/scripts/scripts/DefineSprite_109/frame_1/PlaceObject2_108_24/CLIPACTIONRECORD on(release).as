on(release){
   if(_root.wind == 0)
   {
      _root.wind = Math.random() - 0.5;
      this.gotoAndStop(1);
   }
   else
   {
      _root.wind = 0;
      this.gotoAndStop(2);
   }
}
