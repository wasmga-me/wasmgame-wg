class org.aswing.plaf.basic.frame.TitleBarLayout extends org.aswing.FlowLayout
{
   var getHgap;
   var hgap;
   var vgap;
   static var instance;
   static var ICON_TITLE_WIDTH = 50;
   static var ICON_TITLE_HEIGHT = 20;
   function TitleBarLayout()
   {
      super(org.aswing.FlowLayout.RIGHT,4,4);
   }
   static function createInstance()
   {
      if(instance == null)
      {
         instance = new org.aswing.plaf.basic.frame.TitleBarLayout();
      }
      return instance;
   }
   function getHorizontalGap()
   {
      return this.getHgap();
   }
   function fitSize(size)
   {
      size.change(ICON_TITLE_WIDTH,0);
      size.height = Math.max(size.height,ICON_TITLE_HEIGHT);
      return size;
   }
   function preferredLayoutSize(target)
   {
      var _loc3_ = new org.aswing.geom.Dimension(0,0);
      var _loc8_ = target.getComponentCount();
      var _loc6_ = 0;
      var _loc2_ = 0;
      var _loc5_;
      var _loc4_;
      while(_loc2_ < _loc8_)
      {
         _loc5_ = target.getComponent(_loc2_);
         _loc4_ = _loc5_.getPreferredSize();
         _loc3_.height = Math.max(_loc3_.height,_loc4_.height);
         if(_loc5_.isVisible())
         {
            if(_loc6_ > 0)
            {
               _loc3_.width += this.hgap;
            }
            _loc3_.width += _loc4_.width;
            _loc6_ = _loc6_ + 1;
         }
         _loc2_ = _loc2_ + 1;
      }
      var _loc9_ = target.getInsets();
      _loc3_.width += _loc9_.left + _loc9_.right + this.hgap * 2;
      _loc3_.height += _loc9_.top + _loc9_.bottom + this.vgap * 2;
      return this.fitSize(_loc3_);
   }
   function minimumLayoutSize(target)
   {
      return this.preferredLayoutSize(target);
   }
}
