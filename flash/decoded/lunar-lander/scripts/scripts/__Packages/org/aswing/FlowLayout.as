class org.aswing.FlowLayout extends org.aswing.EmptyLayout
{
   var align;
   var hgap;
   var vgap;
   static var LEFT = 0;
   static var CENTER = 1;
   static var RIGHT = 2;
   function FlowLayout(align, hgap, vgap)
   {
      super();
      if(align == undefined)
      {
         align = LEFT;
      }
      if(hgap == undefined)
      {
         hgap = 5;
      }
      if(vgap == undefined)
      {
         vgap = 5;
      }
      this.hgap = hgap;
      this.vgap = vgap;
      this.setAlignment(align);
   }
   function getAlignment()
   {
      return this.align;
   }
   function setAlignment(align)
   {
      this.align = align;
   }
   function getHgap()
   {
      return this.hgap;
   }
   function setHgap(hgap)
   {
      this.hgap = hgap;
   }
   function getVgap()
   {
      return this.vgap;
   }
   function setVgap(vgap)
   {
      this.vgap = vgap;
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
         if(_loc5_.isVisible())
         {
            _loc4_ = _loc5_.getPreferredSize();
            _loc3_.height = Math.max(_loc3_.height,_loc4_.height);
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
      return _loc3_;
   }
   function minimumLayoutSize(target)
   {
      return target.getInsets().getOutsideSize();
   }
   function moveComponents(target, x, y, width, height, rowStart, rowEnd, ltr)
   {
      switch(this.align)
      {
         case LEFT:
            x += !ltr ? width : 0;
            break;
         case CENTER:
            x += width / 2;
            break;
         case RIGHT:
            x += !ltr ? 0 : width;
      }
      var _loc4_ = rowStart;
      var _loc3_;
      var _loc2_;
      var _loc6_;
      while(_loc4_ < rowEnd)
      {
         _loc3_ = target.getComponent(_loc4_);
         _loc2_ = _loc3_.getSize();
         _loc6_ = target.getSize();
         if(_loc3_.isVisible())
         {
            if(ltr)
            {
               _loc3_.setLocation(x,y + (height - _loc2_.height) / 2);
            }
            else
            {
               _loc3_.setLocation(_loc6_.width - x - _loc2_.width,y + (height - _loc2_.height) / 2);
            }
            x += _loc2_.width + this.hgap;
         }
         _loc4_ = _loc4_ + 1;
      }
   }
   function layoutContainer(target)
   {
      var _loc11_ = target.getInsets();
      var _loc14_ = target.getSize();
      var _loc8_ = _loc14_.width - (_loc11_.left + _loc11_.right + this.hgap * 2);
      var _loc12_ = target.getComponentCount();
      var _loc3_ = 0;
      var _loc9_ = _loc11_.top + this.vgap;
      var _loc5_ = 0;
      var _loc10_ = 0;
      var _loc13_ = true;
      var _loc4_ = 0;
      var _loc6_;
      var _loc2_;
      while(_loc4_ < _loc12_)
      {
         _loc6_ = target.getComponent(_loc4_);
         if(_loc6_.isVisible())
         {
            _loc2_ = _loc6_.getPreferredSize();
            _loc6_.setSize(_loc2_.width,_loc2_.height);
            if(_loc3_ == 0 || _loc3_ + _loc2_.width <= _loc8_)
            {
               if(_loc3_ > 0)
               {
                  _loc3_ += this.hgap;
               }
               _loc3_ += _loc2_.width;
               _loc5_ = Math.max(_loc5_,_loc2_.height);
            }
            else
            {
               this.moveComponents(target,_loc11_.left + this.hgap,_loc9_,_loc8_ - _loc3_,_loc5_,_loc10_,_loc4_,_loc13_);
               _loc3_ = _loc2_.width;
               _loc9_ += this.vgap + _loc5_;
               _loc5_ = _loc2_.height;
               _loc10_ = _loc4_;
            }
         }
         _loc4_ = _loc4_ + 1;
      }
      this.moveComponents(target,_loc11_.left + this.hgap,_loc9_,_loc8_ - _loc3_,_loc5_,_loc10_,_loc12_,_loc13_);
   }
   function toString()
   {
      var _loc2_ = "";
      switch(this.align)
      {
         case LEFT:
            _loc2_ = ",align=left";
            break;
         case CENTER:
            _loc2_ = ",align=center";
            break;
         case RIGHT:
            _loc2_ = ",align=right";
      }
      return "FlowLayout[hgap=" + this.hgap + ",vgap=" + this.vgap + _loc2_ + "]";
   }
}
