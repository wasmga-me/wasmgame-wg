class org.aswing.SoftBoxLayout extends org.aswing.EmptyLayout
{
   var align;
   var axis;
   var gap;
   static var X_AXIS = 0;
   static var Y_AXIS = 1;
   static var LEFT = org.aswing.ASWingConstants.LEFT;
   static var CENTER = org.aswing.ASWingConstants.CENTER;
   static var RIGHT = org.aswing.ASWingConstants.RIGHT;
   static var TOP = org.aswing.ASWingConstants.TOP;
   static var BOTTOM = org.aswing.ASWingConstants.BOTTOM;
   function SoftBoxLayout(axis, gap, align)
   {
      super();
      this.setAxis(axis);
      this.setGap(gap);
      this.setAlign(align);
   }
   function setAxis(axis)
   {
      this.axis = axis != undefined ? axis : X_AXIS;
   }
   function getAxis()
   {
      return this.axis;
   }
   function setGap(gap)
   {
      this.gap = gap != undefined ? gap : 0;
   }
   function getGap()
   {
      return this.gap;
   }
   function setAlign(align)
   {
      this.align = align != undefined ? align : LEFT;
   }
   function getAlign()
   {
      return this.align;
   }
   function preferredLayoutSize(target)
   {
      var _loc11_ = target.getComponentCount();
      var _loc12_ = target.getInsets();
      var _loc6_ = 0;
      var _loc7_ = 0;
      var _loc9_ = 0;
      var _loc8_ = 0;
      var _loc3_ = 0;
      var _loc4_;
      var _loc2_;
      var _loc5_;
      while(_loc3_ < _loc11_)
      {
         _loc4_ = target.getComponent(_loc3_);
         if(_loc4_.isVisible())
         {
            _loc2_ = _loc4_.getPreferredSize();
            _loc6_ = Math.max(_loc6_,_loc2_.width);
            _loc7_ = Math.max(_loc7_,_loc2_.height);
            _loc5_ = _loc3_ <= 0 ? 0 : this.gap;
            _loc9_ += _loc2_.width + _loc5_;
            _loc8_ += _loc2_.height + _loc5_;
         }
         _loc3_ = _loc3_ + 1;
      }
      if(this.axis == Y_AXIS)
      {
         _loc7_ = _loc8_;
      }
      else
      {
         _loc6_ = _loc9_;
      }
      var _loc13_ = new org.aswing.geom.Dimension(_loc6_,_loc7_);
      return _loc12_.getOutsideSize(_loc13_);
   }
   function minimumLayoutSize(target)
   {
      return target.getInsets().getOutsideSize();
   }
   function layoutContainer(target)
   {
      var _loc10_ = target.getComponentCount();
      var _loc14_ = target.getSize();
      var _loc12_ = target.getInsets();
      var _loc11_ = _loc12_.getInsideBounds(_loc14_.getBounds());
      var _loc8_ = _loc11_.height;
      var _loc9_ = _loc11_.width;
      var _loc3_ = _loc11_.x;
      var _loc2_ = _loc11_.y;
      var _loc6_;
      var _loc4_;
      var _loc5_;
      var _loc13_;
      if(this.align == RIGHT || this.align == BOTTOM)
      {
         if(this.axis == Y_AXIS)
         {
            _loc2_ += _loc8_;
         }
         else
         {
            _loc3_ += _loc9_;
         }
         _loc6_ = _loc10_ - 1;
         while(_loc6_ >= 0)
         {
            _loc4_ = target.getComponent(_loc6_);
            if(_loc4_.isVisible())
            {
               _loc5_ = _loc4_.getPreferredSize();
               if(this.axis == Y_AXIS)
               {
                  _loc2_ -= _loc5_.height;
                  _loc4_.setBounds(_loc3_,_loc2_,_loc9_,_loc5_.height);
                  _loc2_ -= this.gap;
               }
               else
               {
                  _loc3_ -= _loc5_.width;
                  _loc4_.setBounds(_loc3_,_loc2_,_loc5_.width,_loc8_);
                  _loc3_ -= this.gap;
               }
            }
            _loc6_ = _loc6_ - 1;
         }
      }
      else
      {
         if(this.align == CENTER)
         {
            _loc13_ = _loc12_.getInsideSize(target.getPreferredSize());
            if(this.axis == Y_AXIS)
            {
               _loc2_ = Math.round(_loc2_ + (_loc8_ - _loc13_.height) / 2);
            }
            else
            {
               _loc3_ = Math.round(_loc3_ + (_loc9_ - _loc13_.width) / 2);
            }
         }
         _loc6_ = 0;
         while(_loc6_ < _loc10_)
         {
            _loc4_ = target.getComponent(_loc6_);
            if(_loc4_.isVisible())
            {
               _loc5_ = _loc4_.getPreferredSize();
               if(this.axis == Y_AXIS)
               {
                  _loc4_.setBounds(_loc3_,_loc2_,_loc9_,_loc5_.height);
                  _loc2_ += _loc5_.height + this.gap;
               }
               else
               {
                  _loc4_.setBounds(_loc3_,_loc2_,_loc5_.width,_loc8_);
                  _loc3_ += _loc5_.width + this.gap;
               }
            }
            _loc6_ = _loc6_ + 1;
         }
      }
   }
   function getLayoutAlignmentX(target)
   {
      return 0.5;
   }
   function getLayoutAlignmentY(target)
   {
      return 0.5;
   }
}
