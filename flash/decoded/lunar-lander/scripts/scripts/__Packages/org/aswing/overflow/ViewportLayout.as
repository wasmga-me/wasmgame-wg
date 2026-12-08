class org.aswing.overflow.ViewportLayout extends org.aswing.EmptyLayout
{
   function ViewportLayout()
   {
      super();
   }
   function preferredLayoutSize(parent)
   {
      var _loc1_ = org.aswing.overflow.JViewport(parent);
      var _loc2_ = null;
      if(_loc1_.getView() != null)
      {
         _loc2_ = _loc1_.getView().getPreferredSize();
      }
      else
      {
         _loc2_ = new org.aswing.geom.Dimension(0,0);
      }
      return _loc1_.getViewportPane().getInsets().getOutsideSize(_loc2_);
   }
   function layoutContainer(parent)
   {
      var _loc1_ = org.aswing.overflow.JViewport(parent);
      var _loc6_ = _loc1_.getView();
      if(_loc6_ == null)
      {
         return undefined;
      }
      var _loc5_ = _loc1_.getInsets();
      var _loc7_ = _loc1_.getSize();
      var _loc3_ = _loc1_.toScreenCoordinatesSize(_loc1_.getExtentSize());
      var _loc8_ = new org.aswing.geom.Rectangle(_loc5_.left,_loc5_.top,_loc3_.width,_loc3_.height);
      var _loc4_ = _loc1_.getViewSize();
      var _loc2_ = _loc1_.toScreenCoordinatesLocation(_loc1_.getViewPosition());
      _loc2_.x = Math.round(_loc2_.x);
      _loc2_.y = Math.round(_loc2_.y);
      if(_loc2_.x + _loc3_.width > _loc4_.width)
      {
         _loc2_.x = Math.max(0,_loc4_.width - _loc3_.width);
      }
      if(_loc2_.y + _loc3_.height > _loc4_.height)
      {
         _loc2_.y = Math.max(0,_loc4_.height - _loc3_.height);
      }
      _loc1_.setViewPosition(_loc1_.toViewCoordinatesLocation(_loc2_));
      _loc6_.setSize(_loc4_);
   }
}
