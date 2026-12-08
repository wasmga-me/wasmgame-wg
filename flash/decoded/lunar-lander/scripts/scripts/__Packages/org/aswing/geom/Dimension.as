class org.aswing.geom.Dimension
{
   var height;
   var width;
   function Dimension(width, height)
   {
      this.setSize(width,height);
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
         if(width == undefined)
         {
            width = 0;
         }
         if(height == undefined)
         {
            height = 0;
         }
         this.width = width;
         this.height = height;
      }
   }
   function increase(s)
   {
      this.width += s.width;
      this.height += s.height;
      return this;
   }
   function increaseSize(s)
   {
      return new org.aswing.geom.Dimension(this.width + s.width,this.height + s.height);
   }
   function decrease(s)
   {
      this.width -= s.width;
      this.height -= s.height;
      return this;
   }
   function decreaseSize(s)
   {
      return new org.aswing.geom.Dimension(this.width - s.width,this.height - s.height);
   }
   function change(d, h)
   {
      this.width += d;
      h = h != undefined ? h : d;
      this.height += h;
      return this;
   }
   function changedSize(d, h)
   {
      var _loc2_ = new org.aswing.geom.Dimension(this.width,this.height);
      return _loc2_.change(d,h);
   }
   function combine(width, height)
   {
      if(width instanceof org.aswing.geom.Dimension)
      {
         this.width = Math.max(this.width,width.width);
         this.height = Math.max(this.height,width.height);
      }
      else
      {
         if(width != undefined)
         {
            this.width = Math.max(this.width,width);
         }
         if(height != undefined)
         {
            this.height = Math.max(this.height,height);
         }
      }
      return this;
   }
   function combineSize(width, height)
   {
      return this.clone().combine(width,height);
   }
   function intersect(width, height)
   {
      if(width instanceof org.aswing.geom.Dimension)
      {
         this.width = Math.min(this.width,width.width);
         this.height = Math.min(this.height,width.height);
      }
      else
      {
         if(width != undefined)
         {
            this.width = Math.min(this.width,width);
         }
         if(height != undefined)
         {
            this.height = Math.min(this.height,height);
         }
      }
      return this;
   }
   function intersectSize(width, height)
   {
      return this.clone().intersect(width,height);
   }
   function getBounds(x, y)
   {
      var _loc3_ = new org.aswing.geom.Point(x,y);
      var _loc2_ = new org.aswing.geom.Rectangle();
      _loc2_.setLocation(_loc3_);
      _loc2_.setSize(this.width,this.height);
      return _loc2_;
   }
   function equals(o)
   {
      var _loc2_ = org.aswing.geom.Dimension(o);
      return this.width === _loc2_.width && this.height === _loc2_.height;
   }
   function clone()
   {
      return new org.aswing.geom.Dimension(this.width,this.height);
   }
   function toString()
   {
      return "Dimension(" + this.width + "," + this.height + ")";
   }
}
