var xdir = Math.floor(Math.random() * 2);
var ydir = Math.floor(Math.random() * 2);
var speed = 1;
this.onEnterFrame = function()
{
   if(xdir == 0)
   {
      this._x -= speed;
      if(this._rotation > -10)
      {
         this._rotation -= speed / 8;
      }
   }
   else
   {
      this._x += speed;
      if(this._rotation < 10)
      {
         this._rotation += speed / 8;
      }
   }
};
