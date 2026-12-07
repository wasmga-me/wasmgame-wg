class org.aswing.ScrollPaneLayout extends org.aswing.EmptyLayout
{
   var style;
   static var TOP_LEFT = 3;
   static var TOP_RIGHT = 2;
   static var BOTTOM_LEFT = 1;
   static var BOTTOM_RIGHT = 0;
   function ScrollPaneLayout(style)
   {
      super();
      this.style = style != undefined ? style : BOTTOM_RIGHT;
   }
   function minimumLayoutSize(target)
   {
      var _loc4_;
      var _loc3_;
      var _loc6_;
      var _loc8_;
      var _loc5_;
      if(target instanceof org.aswing.JScrollPane)
      {
         _loc4_ = org.aswing.JScrollPane(target);
         _loc3_ = this.getScrollBarsSize(_loc4_);
         _loc6_ = _loc4_.getInsets();
         _loc3_ = _loc3_.increase(_loc6_.getOutsideSize());
         _loc8_ = _loc4_.getVerticalScrollBar();
         _loc5_ = _loc4_.getViewport();
         if(_loc5_ != null)
         {
            _loc6_ = _loc5_.getViewportPane().getInsets();
            _loc3_.increase(_loc6_.getOutsideSize());
            _loc3_.increase(_loc5_.getViewportPane().getMinimumSize());
         }
         return _loc3_;
      }
      super.minimumLayoutSize(target);
   }
   function getScrollBarsSize(scrollPane)
   {
      var _loc2_ = scrollPane.getVerticalScrollBar();
      var _loc4_ = scrollPane.getHorizontalScrollBar();
      var _loc1_ = new org.aswing.geom.Dimension();
      if(_loc2_ != null && scrollPane.getVerticalScrollBarPolicy() == org.aswing.JScrollPane.SCROLLBAR_ALWAYS)
      {
         _loc1_.increase(_loc2_.getPreferredSize());
      }
      if(_loc4_ != null && scrollPane.getHorizontalScrollBarPolicy() == org.aswing.JScrollPane.SCROLLBAR_ALWAYS)
      {
         _loc1_.increase(_loc2_.getPreferredSize());
      }
      return _loc1_;
   }
   function preferredLayoutSize(target)
   {
      var _loc4_;
      var _loc7_;
      var _loc3_;
      var _loc5_;
      if(target instanceof org.aswing.JScrollPane)
      {
         _loc4_ = org.aswing.JScrollPane(target);
         _loc7_ = _loc4_.getInsets();
         _loc3_ = _loc7_.getOutsideSize();
         _loc3_.increase(this.getScrollBarsSize(_loc4_));
         _loc5_ = _loc4_.getViewport();
         if(_loc5_ != null)
         {
            _loc3_.increase(_loc5_.getViewportPane().getPreferredSize());
         }
         return _loc3_;
      }
      return super.preferredLayoutSize(target);
   }
   function layoutContainer(target)
   {
      var _loc8_;
      var _loc5_;
      var _loc7_;
      var _loc3_;
      var _loc24_;
      var _loc23_;
      var _loc2_;
      var _loc22_;
      var _loc18_;
      var _loc15_;
      var _loc12_;
      var _loc13_;
      var _loc6_;
      var _loc11_;
      var _loc16_;
      var _loc14_;
      var _loc4_;
      var _loc25_;
      var _loc17_;
      var _loc21_;
      var _loc10_;
      var _loc9_;
      var _loc20_;
      var _loc19_;
      if(target instanceof org.aswing.JScrollPane)
      {
         _loc8_ = org.aswing.JScrollPane(target);
         _loc5_ = _loc8_.getViewport();
         _loc7_ = _loc8_.getVerticalScrollBar();
         _loc3_ = _loc8_.getHorizontalScrollBar();
         _loc24_ = _loc8_.getSize();
         _loc23_ = _loc8_.getInsets();
         _loc2_ = _loc23_.getInsideBounds(_loc24_.getBounds());
         _loc22_ = _loc7_.getPreferredSize();
         _loc18_ = _loc3_.getPreferredSize();
         _loc25_ = _loc5_.getViewportPane();
         _loc17_ = 0;
         _loc21_ = 0;
         if(_loc8_.getHorizontalScrollBarPolicy() == org.aswing.JScrollPane.SCROLLBAR_ALWAYS)
         {
            _loc21_ = _loc18_.height;
         }
         if(_loc8_.getVerticalScrollBarPolicy() == org.aswing.JScrollPane.SCROLLBAR_ALWAYS)
         {
            _loc17_ = _loc22_.width;
         }
         _loc5_.setViewportTestSize(new org.aswing.geom.Dimension(_loc2_.width - _loc17_,_loc2_.height - _loc21_));
         _loc10_ = _loc5_.getExtentSize();
         _loc9_ = _loc5_.getViewSize();
         _loc6_ = _loc22_.width;
         _loc4_ = _loc18_.height;
         if(_loc8_.getHorizontalScrollBarPolicy() == org.aswing.JScrollPane.SCROLLBAR_NEVER)
         {
            _loc3_.setVisible(false);
            _loc4_ = 0;
         }
         else if(_loc9_.width <= _loc10_.width)
         {
            if(_loc3_.isEnabled())
            {
               _loc3_.setEnabled(false);
            }
            if(_loc8_.getHorizontalScrollBarPolicy() != org.aswing.JScrollPane.SCROLLBAR_ALWAYS)
            {
               _loc3_.setVisible(false);
               _loc4_ = 0;
            }
            else
            {
               _loc3_.setVisible(true);
            }
         }
         else
         {
            _loc3_.setVisible(true);
            if(!_loc3_.isEnabled())
            {
               _loc3_.setEnabled(true);
            }
         }
         if(_loc4_ != _loc21_)
         {
            _loc5_.setViewportTestSize(new org.aswing.geom.Dimension(_loc2_.width,_loc2_.height - _loc4_));
            _loc10_ = _loc5_.getExtentSize();
            _loc9_ = _loc5_.getViewSize();
         }
         if(_loc8_.getVerticalScrollBarPolicy() == org.aswing.JScrollPane.SCROLLBAR_NEVER)
         {
            _loc7_.setVisible(false);
            _loc6_ = 0;
         }
         else if(_loc9_.height <= _loc10_.height)
         {
            _loc7_.setEnabled(false);
            if(_loc8_.getVerticalScrollBarPolicy() != org.aswing.JScrollPane.SCROLLBAR_ALWAYS)
            {
               _loc7_.setVisible(false);
               _loc6_ = 0;
            }
            else
            {
               _loc7_.setVisible(true);
            }
         }
         else
         {
            _loc7_.setVisible(true);
            if(!_loc7_.isEnabled())
            {
               _loc7_.setEnabled(true);
            }
         }
         if(_loc6_ != _loc17_)
         {
            _loc5_.setViewportTestSize(new org.aswing.geom.Dimension(_loc2_.width - _loc6_,_loc2_.height - _loc4_));
            _loc10_ = _loc5_.getExtentSize();
            _loc9_ = _loc5_.getViewSize();
         }
         if(_loc9_.width > _loc10_.width && _loc8_.getHorizontalScrollBarPolicy() == org.aswing.JScrollPane.SCROLLBAR_AS_NEEDED)
         {
            if(!_loc3_.isVisible())
            {
               _loc3_.setEnabled(true);
               _loc3_.setVisible(true);
               _loc4_ = _loc18_.height;
               _loc5_.setViewportTestSize(new org.aswing.geom.Dimension(_loc2_.width - _loc6_,_loc2_.height - _loc4_));
               _loc10_ = _loc5_.getExtentSize();
               _loc9_ = _loc5_.getViewSize();
            }
         }
         _loc20_ = _loc2_.x;
         _loc19_ = _loc2_.y;
         if(this.style == TOP_LEFT)
         {
            _loc15_ = _loc2_.x;
            _loc12_ = _loc2_.y + _loc4_;
            _loc13_ = _loc2_.height - _loc4_;
            _loc11_ = _loc2_.x + _loc6_;
            _loc16_ = _loc2_.y;
            _loc14_ = _loc2_.width - _loc6_;
            _loc19_ += _loc4_;
            _loc20_ += _loc6_;
         }
         else if(this.style == TOP_RIGHT)
         {
            _loc15_ = _loc2_.x + _loc2_.width - _loc6_;
            _loc12_ = _loc2_.y + _loc4_;
            _loc13_ = _loc2_.height - _loc4_;
            _loc11_ = _loc2_.x;
            _loc16_ = _loc2_.y;
            _loc14_ = _loc2_.width - _loc6_;
            _loc19_ += _loc4_;
         }
         else if(this.style == BOTTOM_LEFT)
         {
            _loc15_ = _loc2_.x;
            _loc12_ = _loc2_.y;
            _loc13_ = _loc2_.height - _loc4_;
            _loc11_ = _loc2_.x + _loc6_;
            _loc16_ = _loc2_.y + _loc2_.height - _loc4_;
            _loc14_ = _loc2_.width - _loc6_;
            _loc20_ += _loc6_;
         }
         else
         {
            _loc15_ = _loc2_.x + _loc2_.width - _loc6_;
            _loc12_ = _loc2_.y;
            _loc13_ = _loc2_.height - _loc4_;
            _loc11_ = _loc2_.x;
            _loc16_ = _loc2_.y + _loc2_.height - _loc4_;
            _loc14_ = _loc2_.width - _loc6_;
         }
         if(_loc7_.isVisible())
         {
            _loc7_.setBounds(_loc15_,_loc12_,_loc6_,_loc13_);
         }
         if(_loc3_.isVisible())
         {
            _loc3_.setBounds(_loc11_,_loc16_,_loc14_,_loc4_);
         }
         _loc25_.setBounds(_loc20_,_loc19_,_loc2_.width - _loc6_,_loc2_.height - _loc4_);
         if(_loc3_.isVisible())
         {
            _loc3_.setValues(Math.max(Math.min(_loc3_.getValue(),_loc9_.width - _loc10_.width),0),_loc10_.width,0,_loc9_.width);
            _loc3_.setUnitIncrement(_loc5_.getHorizontalUnitIncrement());
            _loc3_.setBlockIncrement(_loc5_.getHorizontalBlockIncrement());
         }
         if(_loc7_.isVisible())
         {
            _loc7_.setValues(Math.max(Math.min(_loc7_.getValue(),_loc9_.height - _loc10_.height),0),_loc10_.height,0,_loc9_.height);
            _loc7_.setUnitIncrement(_loc5_.getVerticalUnitIncrement());
            _loc7_.setBlockIncrement(_loc5_.getVerticalBlockIncrement());
         }
      }
   }
}
