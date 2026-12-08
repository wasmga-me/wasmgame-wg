class org.aswing.plaf.basic.BasicScrollPaneUI extends org.aswing.plaf.ScrollPaneUI
{
   var adjusterListener;
   var lastViewport;
   var scrollPane;
   var scrollPaneListener;
   var viewportChangedListener;
   var viewportStateChangeListener;
   function BasicScrollPaneUI()
   {
      super();
   }
   function installUI(c)
   {
      this.scrollPane = org.aswing.JScrollPane(c);
      this.installDefaults();
      this.installComponents();
      this.installListeners();
   }
   function uninstallUI(c)
   {
      this.scrollPane = org.aswing.JScrollPane(c);
      this.uninstallDefaults();
      this.uninstallComponents();
      this.uninstallListeners();
   }
   function installDefaults()
   {
      org.aswing.LookAndFeel.installBasicProperties(this.scrollPane,"ScrollPane.border");
      org.aswing.LookAndFeel.installBorder(this.scrollPane,"ScrollPane.border");
   }
   function uninstallDefaults()
   {
      org.aswing.LookAndFeel.uninstallBorder(this.scrollPane);
   }
   function installComponents()
   {
   }
   function uninstallComponents()
   {
   }
   function installListeners()
   {
      this.scrollPaneListener = this.scrollPane.addEventListener(org.aswing.Container.ON_COM_ADDED,this.__comAdded,this);
      this.adjusterListener = this.scrollPane.addAdjustmentListener(this.__adjustChanged,this);
      this.viewportChangedListener = this.scrollPane.addEventListener(org.aswing.JScrollPane.ON_VIEWPORT_CHANGED,this.__viewportChanged,this);
      this.__viewportChanged();
   }
   function uninstallListeners()
   {
      this.scrollPane.removeEventListener(this.scrollPaneListener);
      this.scrollPane.removeEventListener(this.adjusterListener);
      this.scrollPane.removeEventListener(this.viewportChangedListener);
      this.scrollPane.getViewport().removeEventListener(this.viewportStateChangeListener);
   }
   function syncScrollPaneWithViewport()
   {
      var _loc2_ = this.scrollPane.getViewport();
      var _loc4_ = this.scrollPane.getVerticalScrollBar();
      var _loc5_ = this.scrollPane.getHorizontalScrollBar();
      var _loc3_;
      var _loc7_;
      var _loc8_;
      var _loc6_;
      var _loc9_;
      var _loc10_;
      if(_loc2_ != null)
      {
         _loc3_ = _loc2_.getExtentSize();
         if(_loc3_.width <= 0 || _loc3_.height <= 0)
         {
            return undefined;
         }
         _loc7_ = _loc2_.getViewSize();
         _loc8_ = _loc2_.getViewPosition();
         if(_loc4_ != null)
         {
            _loc6_ = _loc3_.height;
            _loc9_ = _loc7_.height;
            _loc10_ = Math.max(0,Math.min(_loc8_.y,_loc9_ - _loc6_));
            _loc4_.setValues(_loc10_,_loc6_,0,_loc9_);
            _loc4_.setUnitIncrement(_loc2_.getVerticalUnitIncrement());
            _loc4_.setBlockIncrement(_loc2_.getVerticalBlockIncrement());
         }
         if(_loc5_ != null)
         {
            _loc6_ = _loc3_.width;
            _loc9_ = _loc7_.width;
            _loc10_ = Math.max(0,Math.min(_loc8_.x,_loc9_ - _loc6_));
            _loc5_.setValues(_loc10_,_loc6_,0,_loc9_);
            _loc5_.setUnitIncrement(_loc2_.getHorizontalUnitIncrement());
            _loc5_.setBlockIncrement(_loc2_.getHorizontalBlockIncrement());
         }
      }
   }
   function __viewportChanged()
   {
      this.lastViewport.removeEventListener(this.viewportStateChangeListener);
      this.lastViewport = this.scrollPane.getViewport();
      this.viewportStateChangeListener = this.lastViewport.addChangeListener(this.__viewportStateChanged,this);
   }
   function __viewportStateChanged()
   {
      this.syncScrollPaneWithViewport();
   }
   function __comAdded(source, child)
   {
      var _loc2_ = this.scrollPane.getViewport().getViewportPane();
      if(child == _loc2_)
      {
         _loc2_.removeEventListener(this.viewportStateChangeListener);
         _loc2_.addEventListener(this.viewportStateChangeListener);
         this.syncScrollPaneWithViewport();
      }
   }
   function __adjustChanged()
   {
      var _loc2_ = this.scrollPane.getViewport();
      _loc2_.scrollRectToVisible(this.scrollPane.getVisibleRect());
   }
}
