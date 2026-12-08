class Fragment extends MovieClip
{
   var dx;
   var dy;
   var frame;
   var rotate;
   var ticks;
   var xVel;
   var yVel;
   function Fragment()
   {
      super();
      this.gotoAndStop(this.frame);
      if(this.frame == 2)
      {
         this._alpha = 25;
      }
      else
      {
         this._alpha = 100;
      }
   }
   function onEnterFrame()
   {
      if(_root.game.gameState != 1)
      {
         return undefined;
      }
      if(this.ticks-- <= 0)
      {
         this.removeMovieClip();
      }
      else
      {
         this.xVel -= this.xVel / (this.ticks + 1);
         this.yVel -= this.yVel / (this.ticks + 1);
         this.dx -= this.dx / (this.ticks + 1);
         this.dy -= this.dy / (this.ticks + 1);
         this._x += this.xVel;
         this._y += this.yVel;
         if(this.rotate > 0)
         {
            this._rotation += this.rotate;
         }
      }
   }
}
