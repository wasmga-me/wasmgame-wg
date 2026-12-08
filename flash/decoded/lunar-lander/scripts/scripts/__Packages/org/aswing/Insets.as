class org.aswing.Insets
{
   var bottom;
   var left;
   var right;
   var top;
   function Insets(top, left, bottom, right)
   {
      if(top == undefined)
      {
         top = 0;
      }
      if(left == undefined)
      {
         left = 0;
      }
      if(bottom == undefined)
      {
         bottom = 0;
      }
      if(right == undefined)
      {
         right = 0;
      }
      this.top = top;
      this.left = left;
      this.bottom = bottom;
      this.right = right;
   }
   static function createIdentic(edge)
   {
      return new org.aswing.Insets(edge,edge,edge,edge);
   }
   function addInsets(insets)
   {
      this.top += insets.top;
      this.left += insets.left;
      this.bottom += insets.bottom;
      this.right += insets.right;
      return this;
   }
   function getMarginWidth()
   {
      return this.left + this.right;
   }
   function getMarginHeight()
   {
      return this.top + this.bottom;
   }
   function getInsideBounds(bounds)
   {
      var _loc2_ = new org.aswing.geom.Rectangle(bounds);
      _loc2_.x += this.left;
      _loc2_.y += this.top;
      _loc2_.width -= this.left + this.right;
      _loc2_.height -= this.top + this.bottom;
      return _loc2_;
   }
   function getOutsideBounds(bounds)
   {
      var _loc2_ = new org.aswing.geom.Rectangle(bounds);
      _loc2_.x -= this.left;
      _loc2_.y -= this.top;
      _loc2_.width += this.left + this.right;
      _loc2_.height += this.top + this.bottom;
      return _loc2_;
   }
   function getOutsideSize(size)
   {
      var _loc2_ = new org.aswing.geom.Dimension(size);
      _loc2_.width += this.left + this.right;
      _loc2_.height += this.top + this.bottom;
      return _loc2_;
   }
   function getInsideSize(size)
   {
      var _loc2_ = new org.aswing.geom.Dimension(size);
      _loc2_.width -= this.left + this.right;
      _loc2_.height -= this.top + this.bottom;
      return _loc2_;
   }
   function equals(o)
   {
      var _loc2_ = org.aswing.Insets(o);
      if(_loc2_ == null)
      {
         return false;
      }
      return _loc2_.bottom == this.bottom && _loc2_.left == this.left && _loc2_.right == this.right && _loc2_.top == this.top;
   }
   function toString()
   {
      return "Insets(top:" + this.top + ", left:" + this.left + ", bottom:" + this.bottom + ", right:" + this.right + ")";
   }
}
