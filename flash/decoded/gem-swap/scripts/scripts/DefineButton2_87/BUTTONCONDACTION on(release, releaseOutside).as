on(release, releaseOutside){
   if(base.ready)
   {
      var dx = _xmouse - this.mMouseX;
      var dy = _ymouse - this.mMouseY;
      if(Math.abs(dx) > Math.abs(dy))
      {
         if(dx >= 12)
         {
            base.dopick(null,this.x + 1,this.y);
         }
         else if(dx <= -12)
         {
            base.dopick(null,this.x - 1,this.y);
         }
      }
      else if(dy >= 12)
      {
         base.dopick(null,this.x,this.y + 1);
      }
      else if(dy <= -12)
      {
         base.dopick(null,this.x,this.y - 1);
      }
   }
}
