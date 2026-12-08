class org.aswing.BoxLayout extends org.aswing.EmptyLayout
{
   var axis;
   var gap;
   static var X_AXIS = 0;
   static var Y_AXIS = 1;
   function BoxLayout(axis, gap)
   {
      super();
      this.setAxis(axis);
      this.setGap(gap);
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
   function preferredLayoutSize(target)
   {
      var _loc9_ = target.getComponentCount();
      var _loc10_ = target.getInsets();
      var _loc5_ = 0;
      var _loc6_ = 0;
      var _loc7_ = 0;
      var _loc2_ = 0;
      var _loc3_;
      var _loc4_;
      while(_loc2_ < _loc9_)
      {
         _loc3_ = target.getComponent(_loc2_);
         if(_loc3_.isVisible())
         {
            _loc4_ = _loc3_.getPreferredSize();
            _loc5_ = Math.max(_loc5_,_loc4_.width);
            _loc6_ = Math.max(_loc6_,_loc4_.height);
            _loc7_ = _loc7_ + 1;
         }
         _loc2_ = _loc2_ + 1;
      }
      if(this.axis == Y_AXIS)
      {
         _loc6_ *= _loc7_;
         if(_loc7_ > 0)
         {
            _loc6_ += (_loc7_ - 1) * this.gap;
         }
      }
      else
      {
         _loc5_ *= _loc7_;
         if(_loc7_ > 0)
         {
            _loc5_ += (_loc7_ - 1) * this.gap;
         }
      }
      var _loc11_ = new org.aswing.geom.Dimension(_loc5_,_loc6_);
      return _loc10_.getOutsideSize(_loc11_);
   }
   function minimumLayoutSize(target)
   {
      return target.getInsets().getOutsideSize();
   }
   function maximumLayoutSize(target)
   {
      var _loc9_ = target.getComponentCount();
      var _loc10_ = target.getInsets();
      var _loc5_ = 0;
      var _loc6_ = 0;
      var _loc7_ = 0;
      var _loc2_ = 0;
      var _loc3_;
      var _loc4_;
      while(_loc2_ < _loc9_)
      {
         _loc3_ = target.getComponent(_loc2_);
         if(_loc3_.isVisible())
         {
            _loc4_ = _loc3_.getMaximumSize();
            _loc5_ = Math.max(_loc5_,_loc4_.width);
            _loc6_ = Math.max(_loc6_,_loc4_.height);
            _loc7_ = _loc7_ + 1;
         }
         _loc2_ = _loc2_ + 1;
      }
      if(this.axis == Y_AXIS)
      {
         _loc6_ *= _loc7_;
         if(_loc7_ > 0)
         {
            _loc6_ += (_loc7_ - 1) * this.gap;
         }
      }
      else
      {
         _loc5_ *= _loc7_;
         if(_loc7_ > 0)
         {
            _loc5_ += (_loc7_ - 1) * this.gap;
         }
      }
      var _loc11_ = new org.aswing.geom.Dimension(_loc5_,_loc6_);
      return _loc10_.getOutsideSize(_loc11_);
   }
   function layoutContainer(target)
   {
      var _loc5_ = target.getComponentCount();
      var _loc8_ = 0;
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < _loc5_)
      {
         _loc3_ = target.getComponent(_loc2_);
         if(_loc3_.isVisible())
         {
            _loc8_ = _loc8_ + 1;
         }
         _loc2_ = _loc2_ + 1;
      }
      var _loc15_ = target.getSize();
      var _loc14_ = target.getInsets();
      var _loc11_ = _loc14_.getInsideBounds(_loc15_.getBounds());
      var _loc9_;
      var _loc10_;
      if(this.axis == Y_AXIS)
      {
         _loc9_ = Math.floor((_loc11_.height - (_loc8_ - 1) * this.gap) / _loc8_);
         _loc10_ = _loc11_.width;
      }
      else
      {
         _loc9_ = _loc11_.height;
         _loc10_ = Math.floor((_loc11_.width - (_loc8_ - 1) * this.gap) / _loc8_);
      }
      var _loc7_ = _loc11_.x;
      var _loc6_ = _loc11_.y;
      var _loc12_ = this.axis != Y_AXIS ? _loc10_ + this.gap : 0;
      var _loc13_ = this.axis != Y_AXIS ? 0 : _loc9_ + this.gap;
      _loc2_ = 0;
      while(_loc2_ < _loc5_)
      {
         _loc3_ = target.getComponent(_loc2_);
         if(_loc3_.isVisible())
         {
            _loc3_.setBounds(_loc7_,_loc6_,_loc10_,_loc9_);
            _loc7_ += _loc12_;
            _loc6_ += _loc13_;
         }
         _loc2_ = _loc2_ + 1;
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
