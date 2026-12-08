on(release){
   if(_root.wall)
   {
      _root.wall = false;
      this.gotoAndStop(2);
   }
   else
   {
      _root.wall = true;
      this.gotoAndStop(1);
   }
}
