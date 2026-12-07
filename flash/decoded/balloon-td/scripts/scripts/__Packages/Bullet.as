var §\x01§ = 788;
var §\x0f§ = 1;
class Bullet extends MovieClip
{
   var alive;
   var game;
   var hashit;
   var isspread;
   var lifespan;
   var pierceCount;
   var timealive;
   var type;
   var vx;
   var vy;
   function Bullet()
   {
      super();
      this.vx = this.vy = 0;
      this.hashit = false;
      this.alive = true;
      this.cacheAsBitmap = true;
      this.isspread = false;
      this.pierceCount = 0;
   }
   function Init()
   {
      this.timealive = 0;
      switch(this.type)
      {
         case "dart":
            this.lifespan = 7;
            break;
         case "spikey":
            this.lifespan = 22;
            break;
         case "tack":
            this.lifespan = 5;
            break;
         case "ice":
            this.lifespan = 10;
            break;
         case "bomb":
            this.lifespan = 18;
            break;
         case "super":
            this.lifespan = 20;
         default:
            return;
      }
   }
   function DeleteMe()
   {
      this.alive = false;
      this.game.RemoveBullet(this);
      this.removeMovieClip();
   }
   function Update()
   {
      this.timealive++;
      if(this.timealive > this.lifespan)
      {
         this.DeleteMe();
         return undefined;
      }
      this._x += this.vx;
      this._y += this.vy;
   }
   function GetDistSq(x1, y1, x2, y2)
   {
      var _loc2_ = x1 - x2;
      var _loc1_ = y1 - y2;
      var _loc3_ = _loc2_ * _loc2_ + _loc1_ * _loc1_;
      return _loc3_;
   }
}
