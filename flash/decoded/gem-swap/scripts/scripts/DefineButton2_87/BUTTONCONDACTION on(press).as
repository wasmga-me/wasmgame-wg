on(press){
   this.mMouseX = this._xmouse;
   this.mMouseY = this._ymouse;
   if(base.ready)
   {
      if(Key.isDown(16) && base.hack)
      {
         z = z >= base.types ? 1 : z + 1;
         this.gotoAndStop(z);
      }
      else
      {
         base.doPick(this,this.x,this.y);
      }
   }
}
