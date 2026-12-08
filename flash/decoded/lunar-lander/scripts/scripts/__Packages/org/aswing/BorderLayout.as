class org.aswing.BorderLayout extends org.aswing.EmptyLayout
{
   var center;
   var defaultConstraints;
   var east;
   var firstItem;
   var firstLine;
   var hgap;
   var lastItem;
   var lastLine;
   var north;
   var south;
   var strategy;
   var vgap;
   var west;
   static var STRATEGY_HORIZONTAL = 0;
   static var STRATEGY_VERTICAL = 1;
   static var NORTH = "North";
   static var SOUTH = "South";
   static var EAST = "East";
   static var WEST = "West";
   static var CENTER = "Center";
   static var BEFORE_FIRST_LINE = "First";
   static var AFTER_LAST_LINE = "Last";
   static var BEFORE_LINE_BEGINS = "Before";
   static var AFTER_LINE_ENDS = "After";
   static var PAGE_START = BEFORE_FIRST_LINE;
   static var PAGE_END = AFTER_LAST_LINE;
   static var LINE_START = BEFORE_LINE_BEGINS;
   static var LINE_END = AFTER_LINE_ENDS;
   function BorderLayout(hgap, vgap, strategy)
   {
      super();
      if(hgap == undefined)
      {
         hgap = 0;
      }
      if(vgap == undefined)
      {
         vgap = 0;
      }
      if(strategy == undefined)
      {
         strategy = STRATEGY_HORIZONTAL;
      }
      this.hgap = hgap;
      this.vgap = vgap;
      this.strategy = strategy;
      this.defaultConstraints = CENTER;
   }
   function setDefaultConstraints(constraints)
   {
      this.defaultConstraints = constraints.toString();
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
   function setStrategy(strategy)
   {
      this.strategy = strategy;
   }
   function getStrategy()
   {
      return this.strategy;
   }
   function addLayoutComponent(comp, constraints)
   {
      this.addLayoutComponentByAlign(constraints.toString(),comp);
   }
   function addLayoutComponentByAlign(name, comp)
   {
      if(name == null)
      {
         name = this.defaultConstraints;
      }
      if(CENTER == name)
      {
         this.center = comp;
      }
      else if(NORTH == name)
      {
         this.north = comp;
      }
      else if(SOUTH == name)
      {
         this.south = comp;
      }
      else if(EAST == name)
      {
         this.east = comp;
      }
      else if(WEST == name)
      {
         this.west = comp;
      }
      else if(BEFORE_FIRST_LINE == name)
      {
         this.firstLine = comp;
      }
      else if(AFTER_LAST_LINE == name)
      {
         this.lastLine = comp;
      }
      else if(BEFORE_LINE_BEGINS == name)
      {
         this.firstItem = comp;
      }
      else if(AFTER_LINE_ENDS == name)
      {
         this.lastItem = comp;
      }
      else
      {
         this.center = comp;
      }
   }
   function removeLayoutComponent(comp)
   {
      if(comp == this.center)
      {
         this.center = null;
      }
      else if(comp == this.north)
      {
         this.north = null;
      }
      else if(comp == this.south)
      {
         this.south = null;
      }
      else if(comp == this.east)
      {
         this.east = null;
      }
      else if(comp == this.west)
      {
         this.west = null;
      }
      if(comp == this.firstLine)
      {
         this.firstLine = null;
      }
      else if(comp == this.lastLine)
      {
         this.lastLine = null;
      }
      else if(comp == this.firstItem)
      {
         this.firstItem = null;
      }
      else if(comp == this.lastItem)
      {
         this.lastItem = null;
      }
   }
   function minimumLayoutSize(target)
   {
      return target.getInsets().getOutsideSize();
   }
   function preferredLayoutSize(target)
   {
      var _loc2_ = new org.aswing.geom.Dimension(0,0);
      var _loc5_ = true;
      var _loc4_ = null;
      var _loc3_;
      if(this.strategy == STRATEGY_HORIZONTAL)
      {
         if((_loc4_ = this.getChild(EAST,_loc5_)) != null)
         {
            _loc3_ = _loc4_.getPreferredSize();
            _loc2_.width += _loc3_.width + this.hgap;
            _loc2_.height = Math.max(_loc3_.height,_loc2_.height);
         }
         if((_loc4_ = this.getChild(WEST,_loc5_)) != null)
         {
            _loc3_ = _loc4_.getPreferredSize();
            _loc2_.width += _loc3_.width + this.hgap;
            _loc2_.height = Math.max(_loc3_.height,_loc2_.height);
         }
         if((_loc4_ = this.getChild(CENTER,_loc5_)) != null)
         {
            _loc3_ = _loc4_.getPreferredSize();
            _loc2_.width += _loc3_.width;
            _loc2_.height = Math.max(_loc3_.height,_loc2_.height);
         }
         if((_loc4_ = this.getChild(NORTH,_loc5_)) != null)
         {
            _loc3_ = _loc4_.getPreferredSize();
            _loc2_.width = Math.max(_loc3_.width,_loc2_.width);
            _loc2_.height += _loc3_.height + this.vgap;
         }
         if((_loc4_ = this.getChild(SOUTH,_loc5_)) != null)
         {
            _loc3_ = _loc4_.getPreferredSize();
            _loc2_.width = Math.max(_loc3_.width,_loc2_.width);
            _loc2_.height += _loc3_.height + this.vgap;
         }
      }
      else
      {
         if((_loc4_ = this.getChild(NORTH,_loc5_)) != null)
         {
            _loc3_ = _loc4_.getPreferredSize();
            _loc2_.width += _loc3_.width + this.hgap;
            _loc2_.height = Math.max(_loc3_.height,_loc2_.height);
         }
         if((_loc4_ = this.getChild(SOUTH,_loc5_)) != null)
         {
            _loc3_ = _loc4_.getPreferredSize();
            _loc2_.width += _loc3_.width + this.hgap;
            _loc2_.height = Math.max(_loc3_.height,_loc2_.height);
         }
         if((_loc4_ = this.getChild(CENTER,_loc5_)) != null)
         {
            _loc3_ = _loc4_.getPreferredSize();
            _loc2_.width = Math.max(_loc3_.width,_loc2_.width);
            _loc2_.height += _loc3_.height;
         }
         if((_loc4_ = this.getChild(WEST,_loc5_)) != null)
         {
            _loc3_ = _loc4_.getPreferredSize();
            _loc2_.width = Math.max(_loc3_.width,_loc2_.width);
            _loc2_.height += _loc3_.height + this.vgap;
         }
         if((_loc4_ = this.getChild(WEST,_loc5_)) != null)
         {
            _loc3_ = _loc4_.getPreferredSize();
            _loc2_.width = Math.max(_loc3_.width,_loc2_.width);
            _loc2_.height += _loc3_.height + this.vgap;
         }
      }
      var _loc6_ = target.getInsets();
      _loc2_.width += _loc6_.left + _loc6_.right;
      _loc2_.height += _loc6_.top + _loc6_.bottom;
      return _loc2_;
   }
   function getLayoutAlignmentX(target)
   {
      return 0.5;
   }
   function getLayoutAlignmentY(target)
   {
      return 0.5;
   }
   function layoutContainer(target)
   {
      var _loc10_ = target.getSize();
      var _loc9_ = target.getInsets();
      var _loc4_ = _loc9_.top;
      var _loc6_ = _loc10_.height - _loc9_.bottom;
      var _loc5_ = _loc9_.left;
      var _loc7_ = _loc10_.width - _loc9_.right;
      var _loc8_ = true;
      var _loc2_ = null;
      var _loc3_;
      if(this.strategy == STRATEGY_HORIZONTAL)
      {
         if((_loc2_ = this.getChild(NORTH,_loc8_)) != null)
         {
            _loc3_ = _loc2_.getPreferredSize();
            _loc2_.setBounds(_loc5_,_loc4_,_loc7_ - _loc5_,_loc3_.height);
            _loc4_ += _loc3_.height + this.vgap;
         }
         if((_loc2_ = this.getChild(SOUTH,_loc8_)) != null)
         {
            _loc3_ = _loc2_.getPreferredSize();
            _loc2_.setBounds(_loc5_,_loc6_ - _loc3_.height,_loc7_ - _loc5_,_loc3_.height);
            _loc6_ -= _loc3_.height + this.vgap;
         }
         if((_loc2_ = this.getChild(EAST,_loc8_)) != null)
         {
            _loc3_ = _loc2_.getPreferredSize();
            _loc2_.setBounds(_loc7_ - _loc3_.width,_loc4_,_loc3_.width,_loc6_ - _loc4_);
            _loc7_ -= _loc3_.width + this.hgap;
         }
         if((_loc2_ = this.getChild(WEST,_loc8_)) != null)
         {
            _loc3_ = _loc2_.getPreferredSize();
            _loc2_.setBounds(_loc5_,_loc4_,_loc3_.width,_loc6_ - _loc4_);
            _loc5_ += _loc3_.width + this.hgap;
         }
         if((_loc2_ = this.getChild(CENTER,_loc8_)) != null)
         {
            _loc2_.setBounds(_loc5_,_loc4_,_loc7_ - _loc5_,_loc6_ - _loc4_);
         }
      }
      else
      {
         if((_loc2_ = this.getChild(EAST,_loc8_)) != null)
         {
            _loc3_ = _loc2_.getPreferredSize();
            _loc2_.setBounds(_loc7_ - _loc3_.width,_loc4_,_loc3_.width,_loc6_ - _loc4_);
            _loc7_ -= _loc3_.width + this.hgap;
         }
         if((_loc2_ = this.getChild(WEST,_loc8_)) != null)
         {
            _loc3_ = _loc2_.getPreferredSize();
            _loc2_.setBounds(_loc5_,_loc4_,_loc3_.width,_loc6_ - _loc4_);
            _loc5_ += _loc3_.width + this.hgap;
         }
         if((_loc2_ = this.getChild(NORTH,_loc8_)) != null)
         {
            _loc3_ = _loc2_.getPreferredSize();
            _loc2_.setBounds(_loc5_,_loc4_,_loc7_ - _loc5_,_loc3_.height);
            _loc4_ += _loc3_.height + this.vgap;
         }
         if((_loc2_ = this.getChild(SOUTH,_loc8_)) != null)
         {
            _loc3_ = _loc2_.getPreferredSize();
            _loc2_.setBounds(_loc5_,_loc6_ - _loc3_.height,_loc7_ - _loc5_,_loc3_.height);
            _loc6_ -= _loc3_.height + this.vgap;
         }
         if((_loc2_ = this.getChild(CENTER,_loc8_)) != null)
         {
            _loc2_.setBounds(_loc5_,_loc4_,_loc7_ - _loc5_,_loc6_ - _loc4_);
         }
      }
   }
   function getChild(key, ltr)
   {
      var _loc2_ = null;
      if(key == NORTH)
      {
         _loc2_ = this.firstLine == null ? this.north : this.firstLine;
      }
      else if(key == SOUTH)
      {
         _loc2_ = this.lastLine == null ? this.south : this.lastLine;
      }
      else if(key == WEST)
      {
         _loc2_ = !ltr ? this.lastItem : this.firstItem;
         if(_loc2_ == null)
         {
            _loc2_ = this.west;
         }
      }
      else if(key == EAST)
      {
         _loc2_ = !ltr ? this.firstItem : this.lastItem;
         if(_loc2_ == null)
         {
            _loc2_ = this.east;
         }
      }
      else if(key == CENTER)
      {
         _loc2_ = this.center;
      }
      if(_loc2_ != null && !_loc2_.isVisible())
      {
         _loc2_ = null;
      }
      return _loc2_;
   }
   function toString()
   {
      return "BorderLayout[hgap=" + this.hgap + ",vgap=" + this.vgap + "]";
   }
}
