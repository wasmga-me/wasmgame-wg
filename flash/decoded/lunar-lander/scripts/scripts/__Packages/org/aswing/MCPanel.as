class org.aswing.MCPanel extends org.aswing.Container
{
   var bounds;
   var displayable;
   var focusCycleRoot;
   var getComponentCount;
   var getX;
   var getY;
   var root_mc;
   var setFocusable;
   var setLayout;
   var setLocation;
   var setName;
   static var mcpanels;
   function MCPanel(panelMC, width, height)
   {
      super();
      this.setName("MCPanel");
      this.root_mc = panelMC;
      this.bounds = new org.aswing.geom.Rectangle(panelMC._x,panelMC._y,width != undefined ? width : panelMC._width,height != undefined ? height : panelMC._height);
      this.displayable = true;
      this.setLayout(new org.aswing.EmptyLayout());
      if(mcpanels == undefined)
      {
         mcpanels = new Array();
      }
      this.setFocusable(true);
   }
   static function getMCPanels()
   {
      if(mcpanels == undefined)
      {
         mcpanels = new Array();
      }
      var _loc3_ = mcpanels.length;
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < _loc3_)
      {
         _loc2_ = org.aswing.MCPanel(mcpanels[_loc1_]);
         if(!_loc2_.isLiving())
         {
            mcpanels.splice(_loc1_,1);
            _loc1_ = _loc1_ - 1;
            _loc3_ = _loc3_ - 1;
         }
         _loc1_ = _loc1_ + 1;
      }
      return org.aswing.util.ArrayUtils.cloneArray(mcpanels);
   }
   function insert(i, com, constraints)
   {
      var _loc3_ = this.isLiving();
      super.insert(i,com,constraints);
      if(this.isLiving() && !_loc3_)
      {
         mcpanels.push(this);
      }
   }
   function removeAt(i)
   {
      var _loc3_ = super.removeAt(i);
      if(!this.isLiving())
      {
         org.aswing.util.ArrayUtils.removeAllFromArray(mcpanels,this);
      }
      return _loc3_;
   }
   function isLiving()
   {
      return org.aswing.util.MCUtils.isMovieClipExist(this.root_mc) && this.getComponentCount() > 0;
   }
   function setBorder(b)
   {
      trace("Can not set a Border to MCPanel");
      throw new Error("Can not set a Border to MCPanel");
   }
   function getInsets()
   {
      return new org.aswing.Insets();
   }
   function getPanelMC()
   {
      return this.root_mc;
   }
   function isValidateRoot()
   {
      return true;
   }
   function addTo(parent)
   {
      trace("Cannot add a MCPanel to a Container");
      throw new Error("Cannot add a MCPanel to a Container");
   }
   function createChildMC(nameStart)
   {
      return org.aswing.Component.creater.createMC(this.root_mc,nameStart);
   }
   function destroy()
   {
      super.destroy();
      org.aswing.util.ArrayUtils.removeFromArray(mcpanels,this);
   }
   function removeFromContainer()
   {
      super.removeFromContainer();
   }
   function setGlobalLocation()
   {
      var _loc3_ = new org.aswing.geom.Point();
      this.root_mc.localToGlobal(_loc3_);
      _loc3_.move(- this.getX(),- this.getY());
      var _loc4_ = new org.aswing.geom.Point(arguments[0],arguments[1]);
      _loc4_.move(_loc3_.x,_loc3_.y);
      this.setLocation(_loc4_);
   }
   function getGlobalLocation(p)
   {
      var _loc2_ = new org.aswing.geom.Point();
      this.root_mc.localToGlobal(_loc2_);
      if(p != undefined)
      {
         p.setLocation(_loc2_);
         return p;
      }
      return _loc2_;
   }
   function setFocusCycleRoot(focusCycleRoot)
   {
      this.focusCycleRoot = true;
   }
   function isFocusCycleRoot()
   {
      return true;
   }
   function getFocusCycleRootAncestor()
   {
      return null;
   }
   function getFocusGraphics()
   {
      return null;
   }
   function create()
   {
   }
   function paint(b)
   {
   }
}
