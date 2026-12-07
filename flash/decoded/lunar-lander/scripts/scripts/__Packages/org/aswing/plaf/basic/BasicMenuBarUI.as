class org.aswing.plaf.basic.BasicMenuBarUI extends org.aswing.plaf.MenuBarUI
{
   var menuBar;
   var menuBarLis;
   var menuSelectionLis;
   function BasicMenuBarUI()
   {
      super();
   }
   function installUI(c)
   {
      this.menuBar = org.aswing.overflow.JMenuBar(c);
      this.installDefaults();
      this.installListeners();
   }
   function uninstallUI(c)
   {
      this.menuBar = org.aswing.overflow.JMenuBar(c);
      this.uninstallDefaults();
      this.uninstallListeners();
   }
   function installDefaults()
   {
      var _loc2_ = "MenuBar.";
      org.aswing.LookAndFeel.installColorsAndFont(this.menuBar,_loc2_ + "background",_loc2_ + "foreground",_loc2_ + "font");
      org.aswing.LookAndFeel.installBorder(this.menuBar,_loc2_ + "border");
      org.aswing.LookAndFeel.installBasicProperties(this.menuBar,_loc2_);
      var _loc3_ = this.menuBar.getLayout();
      if(_loc3_ == null || _loc3_ instanceof org.aswing.plaf.UIResource)
      {
         this.menuBar.setLayout(new org.aswing.plaf.basic.DefaultMenuLayout(org.aswing.SoftBoxLayout.X_AXIS));
      }
   }
   function installListeners()
   {
      this.menuSelectionLis = new Object();
      this.menuSelectionLis[org.aswing.overflow.JMenu.ON_SELECTION_CHANGED] = org.aswing.util.Delegate.create(this,this.__menuSelectionChanged);
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < this.menuBar.getComponentCount())
      {
         _loc3_ = this.menuBar.getMenu(_loc2_);
         if(_loc3_ != null)
         {
            _loc3_.addEventListener(this.menuSelectionLis);
         }
         _loc2_ = _loc2_ + 1;
      }
      this.menuBarLis = new Object();
      this.menuBarLis[org.aswing.overflow.JMenuBar.ON_COM_ADDED] = org.aswing.util.Delegate.create(this,this.__childAdded);
      this.menuBarLis[org.aswing.overflow.JMenuBar.ON_COM_REMOVED] = org.aswing.util.Delegate.create(this,this.__childRemoved);
      this.menuBarLis[org.aswing.overflow.JMenuBar.ON_FOCUS_GAINED] = org.aswing.util.Delegate.create(this,this.__barFocusGained);
      this.menuBarLis[org.aswing.overflow.JMenuBar.ON_KEY_DOWN] = org.aswing.util.Delegate.create(this,this.__barKeyDown);
      this.menuBar.addEventListener(this.menuBarLis);
   }
   function uninstallDefaults()
   {
      org.aswing.LookAndFeel.uninstallBorder(this.menuBar);
   }
   function uninstallListeners()
   {
      this.menuBar.removeEventListener(this.menuBarLis);
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < this.menuBar.getComponentCount())
      {
         _loc3_ = this.menuBar.getMenu(_loc2_);
         if(_loc3_ != null)
         {
            _loc3_.removeEventListener(this.menuSelectionLis);
         }
         _loc2_ = _loc2_ + 1;
      }
      this.menuBarLis = null;
      this.menuSelectionLis = null;
   }
   function processKeyEvent(code)
   {
      var _loc4_ = org.aswing.MenuSelectionManager.defaultManager();
      var _loc3_;
      var _loc2_;
      var _loc5_;
      if(_loc4_.isNavigatingKey(code))
      {
         _loc3_ = this.menuBar.getSubElements();
         _loc2_ = [this.menuBar];
         if(_loc3_.length > 0)
         {
            if(_loc4_.isNextItemKey(code) || _loc4_.isNextPageKey(code))
            {
               _loc2_.push(_loc3_[0]);
            }
            else
            {
               _loc2_.push(_loc3_[_loc3_.length - 1]);
            }
            _loc5_ = org.aswing.MenuElement(_loc2_[1]);
            if(_loc5_.getSubElements().length > 0)
            {
               _loc2_.push(_loc5_.getSubElements()[0]);
            }
            _loc4_.setSelectedPath(_loc2_);
         }
      }
   }
   function __barKeyDown()
   {
      if(org.aswing.MenuSelectionManager.defaultManager().getSelectedPath().length == 0)
      {
         this.processKeyEvent(Key.getCode());
      }
   }
   function __menuSelectionChanged()
   {
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < this.menuBar.getComponentCount())
      {
         _loc3_ = this.menuBar.getMenu(_loc2_);
         if(_loc3_ != null && _loc3_.isSelected())
         {
            this.menuBar.getSelectionModel().setSelectedIndex(_loc2_);
            break;
         }
         _loc2_ = _loc2_ + 1;
      }
   }
   function __barFocusGained()
   {
      org.aswing.MenuSelectionManager.defaultManager().setSelectedPath([this.menuBar]);
   }
   function __childAdded(source, child)
   {
      if(child instanceof org.aswing.overflow.JMenu)
      {
         child.addEventListener(this.menuSelectionLis);
      }
   }
   function __childRemoved(source, child)
   {
      if(child instanceof org.aswing.overflow.JMenu)
      {
         child.removeEventListener(this.menuSelectionLis);
      }
   }
}
