class org.aswing.WindowLayout extends org.aswing.EmptyLayout
{
   var contentPane;
   var titleBar;
   static var TITLE = "Title";
   static var CONTENT = "Content";
   function WindowLayout()
   {
      super();
   }
   function addLayoutComponent(comp, constraints)
   {
      if(constraints == TITLE)
      {
         this.titleBar = comp;
      }
      else
      {
         if(constraints != CONTENT)
         {
            trace("ERROR When add component to JFrame, constraints must be TITLE or CONTENT : " + constraints);
            throw new Error("ERROR When add component to JFrame, constraints must be TITLE or CONTENT : " + constraints);
         }
         this.contentPane = comp;
      }
   }
   function getTitleBar()
   {
      return this.titleBar;
   }
   function getContentPane()
   {
      return this.contentPane;
   }
   function removeLayoutComponent(comp)
   {
      if(comp == this.titleBar)
      {
         this.titleBar = null;
      }
      else if(comp == this.contentPane)
      {
         this.contentPane = null;
      }
   }
   function minimumLayoutSize(target)
   {
      var _loc3_ = target.getInsets();
      var _loc2_ = _loc3_.getOutsideSize();
      if(this.titleBar != null)
      {
         _loc2_.increase(this.titleBar.getMinimumSize());
      }
      return _loc2_;
   }
   function preferredLayoutSize(target)
   {
      var _loc5_ = target.getInsets();
      var _loc4_ = _loc5_.getOutsideSize();
      var _loc3_;
      var _loc2_;
      if(this.titleBar != null)
      {
         _loc3_ = this.titleBar.getPreferredSize();
      }
      else
      {
         _loc3_ = new org.aswing.geom.Dimension(0,0);
      }
      if(this.contentPane != null)
      {
         _loc2_ = this.contentPane.getPreferredSize();
      }
      else
      {
         _loc2_ = new org.aswing.geom.Dimension(0,0);
      }
      _loc4_.increase(new org.aswing.geom.Dimension(Math.max(_loc3_.width,_loc2_.width),_loc3_.height + _loc2_.height));
      return _loc4_;
   }
   function layoutContainer(target)
   {
      var _loc5_ = target.getSize();
      var _loc4_ = target.getInsets();
      var _loc2_ = _loc4_.getInsideBounds(_loc5_.getBounds());
      var _loc3_;
      if(this.titleBar != null)
      {
         _loc3_ = this.titleBar.getPreferredSize();
         this.titleBar.setBounds(_loc2_.x,_loc2_.y,_loc2_.width,_loc3_.height);
         _loc2_.y += _loc3_.height;
         _loc2_.height -= _loc3_.height;
      }
      if(this.contentPane != null)
      {
         this.contentPane.setBounds(_loc2_.x,_loc2_.y,_loc2_.width,_loc2_.height);
      }
   }
   function toString()
   {
      return "WindowLayout[]";
   }
}
