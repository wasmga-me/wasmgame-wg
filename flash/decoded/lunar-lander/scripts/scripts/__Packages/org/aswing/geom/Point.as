class org.aswing.geom.Point
{
   var x = 0;
   var y = 0;
   function Point(x, y)
   {
      this.setLocation(x,y);
   }
   function setLocation(x, y)
   {
      if(x instanceof org.aswing.geom.Point)
      {
         this.x = x.x;
         this.y = x.y;
      }
      else
      {
         if(x == undefined)
         {
            x = 0;
         }
         if(y == undefined)
         {
            y = 0;
         }
         this.x = x;
         this.y = y;
      }
   }
   function move(dx, dy)
   {
      this.x += dx;
      this.y += dy;
      return this;
   }
   function moveRadians(angle, distance)
   {
      this.x += Math.cos(angle) * distance;
      this.y += Math.sin(angle) * distance;
      return this;
   }
   function nextPoint(angle, distance)
   {
      return new org.aswing.geom.Point(this.x + Math.cos(angle) * distance,this.y + Math.sin(angle) * distance);
   }
   function distanceSq(tx, ty)
   {
      var _loc3_;
      var _loc2_;
      if(tx instanceof org.aswing.geom.Point)
      {
         _loc3_ = tx.x;
         _loc2_ = tx.y;
      }
      else
      {
         _loc3_ = tx;
         _loc2_ = ty;
      }
      return (this.x - _loc3_) * (this.x - _loc3_) + (this.y - _loc2_) * (this.y - _loc2_);
   }
   function distance(tx, ty)
   {
      return Math.sqrt(this.distanceSq(tx,ty));
   }
   function equals(o)
   {
      var _loc2_ = org.aswing.geom.Point(o);
      return this.x === _loc2_.x && this.y === _loc2_.y;
   }
   function clone()
   {
      return new org.aswing.geom.Point(this.x,this.y);
   }
   function toString()
   {
      return "Point(" + this.x + "," + this.y + ")";
   }
}
