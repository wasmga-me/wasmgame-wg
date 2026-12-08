class org.aswing.geom.Rectangle
{
   var height;
   var width;
   var x;
   var y;
   function Rectangle(x, y, width, height)
   {
      this.setRect(x,y,width,height);
   }
   function setRect(x, y, width, height)
   {
      if(x instanceof org.aswing.geom.Rectangle)
      {
         this.x = x.x;
         this.y = x.y;
         this.width = x.width;
         this.height = x.height;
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
         if(width == undefined)
         {
            width = 0;
         }
         if(height == undefined)
         {
            height = 0;
         }
         this.x = x;
         this.y = y;
         this.width = width;
         this.height = height;
      }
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
         this.x = x;
         this.y = y;
      }
   }
   function setSize(width, height)
   {
      if(width instanceof org.aswing.geom.Dimension)
      {
         this.width = width.width;
         this.height = width.height;
      }
      else
      {
         this.width = width;
         this.height = height;
      }
   }
   function getSize()
   {
      return new org.aswing.geom.Dimension(this.width,this.height);
   }
   function getLocation()
   {
      return new org.aswing.geom.Point(this.x,this.y);
   }
   function union(r)
   {
      var _loc4_ = Math.min(this.x,r.x);
      var _loc6_ = Math.max(this.x + this.width,r.x + r.width);
      var _loc3_ = Math.min(this.y,r.y);
      var _loc5_ = Math.max(this.y + this.height,r.y + r.height);
      return new org.aswing.geom.Rectangle(_loc4_,_loc3_,_loc6_ - _loc4_,_loc5_ - _loc3_);
   }
   function grow(h, v)
   {
      this.x -= h;
      this.y -= v;
      this.width += h * 2;
      this.height += v * 2;
   }
   function move(dx, dy)
   {
      if(dx == undefined)
      {
         dx = 0;
      }
      if(dy == undefined)
      {
         dy = 0;
      }
      this.x += dx;
      this.y += dy;
   }
   function resize(dwidth, dheight)
   {
      if(dwidth == undefined)
      {
         dwidth = 0;
      }
      if(dheight == undefined)
      {
         dheight = 0;
      }
      this.width += dwidth;
      this.height += dheight;
   }
   function leftTop()
   {
      return new org.aswing.geom.Point(this.x,this.y);
   }
   function rightTop()
   {
      return new org.aswing.geom.Point(this.x + this.width,this.y);
   }
   function leftBottom()
   {
      return new org.aswing.geom.Point(this.x,this.y + this.height);
   }
   function rightBottom()
   {
      return new org.aswing.geom.Point(this.x + this.width,this.y + this.height);
   }
   function containsPoint(p)
   {
      if(p.x < this.x || p.y < this.y || p.x > this.x + this.width || p.y > this.y + this.height)
      {
         return false;
      }
      return true;
   }
   function equals(o)
   {
      var _loc2_ = org.aswing.geom.Rectangle(o);
      return this.x === _loc2_.x && this.y === _loc2_.y && this.width === _loc2_.width && this.height === _loc2_.height;
   }
   function clone()
   {
      return new org.aswing.geom.Rectangle(this.x,this.y,this.width,this.height);
   }
   function toString()
   {
      return "Rectangle(x:" + this.x + ",y:" + this.y + ", width:" + this.width + ",height:" + this.height + ")";
   }
}
