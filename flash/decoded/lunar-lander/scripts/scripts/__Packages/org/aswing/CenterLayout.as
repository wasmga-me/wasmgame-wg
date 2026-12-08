class org.aswing.CenterLayout extends org.aswing.EmptyLayout
{
   function CenterLayout()
   {
      super();
   }
   function preferredLayoutSize(target)
   {
      return target.getComponentCount() <= 0 ? target.getInsets().getOutsideSize() : target.getInsets().getOutsideSize(target.getComponent(0).getPreferredSize());
   }
   function layoutContainer(target)
   {
      var _loc7_;
      var _loc6_;
      var _loc1_;
      var _loc4_;
      var _loc2_;
      var _loc3_;
      if(target.getComponentCount() > 0)
      {
         _loc7_ = target.getSize();
         _loc6_ = target.getInsets();
         _loc1_ = _loc6_.getInsideBounds(_loc7_.getBounds());
         _loc4_ = target.getComponent(0);
         _loc2_ = _loc4_.getPreferredSize();
         _loc3_ = new org.aswing.geom.Rectangle();
         _loc3_.setLocation(_loc1_.getLocation());
         _loc3_.setSize(_loc1_.getSize().intersect(_loc2_));
         if(_loc1_.width > _loc2_.width)
         {
            _loc3_.x += (_loc1_.width - _loc2_.width) / 2;
         }
         if(_loc1_.height > _loc2_.height)
         {
            _loc3_.y += (_loc1_.height - _loc2_.height) / 2;
         }
         _loc4_.setBounds(_loc3_);
      }
   }
}
