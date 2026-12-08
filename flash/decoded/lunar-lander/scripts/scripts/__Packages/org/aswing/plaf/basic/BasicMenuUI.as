class org.aswing.plaf.basic.BasicMenuUI extends org.aswing.plaf.basic.BasicMenuItemUI
{
   var menuItem;
   var menuLis;
   var postTimer;
   function BasicMenuUI()
   {
      super();
   }
   function getPropertyPrefix()
   {
      return "Menu";
   }
   function installDefaults()
   {
      super.installDefaults();
      this.updateDefaultBackgroundColor();
   }
   function uninstallDefaults()
   {
      this.menuItem.getModel().setRollOver(false);
      this.menuItem.setSelected(false);
      super.uninstallDefaults();
   }
   function installListeners()
   {
      super.installListeners();
      this.menuLis = new Object();
      this.menuLis[org.aswing.overflow.JMenu.ON_SELECTION_CHANGED] = org.aswing.util.Delegate.create(this,this.__menuSelectionChanged);
      this.menuItem.addEventListener(this.menuLis);
   }
   function uninstallListeners()
   {
      super.uninstallListeners();
      this.menuItem.removeEventListener(this.menuLis);
      this.menuLis = null;
   }
   function getMenu()
   {
      return org.aswing.overflow.JMenu(this.menuItem);
   }
   function updateDefaultBackgroundColor()
   {
      if(!org.aswing.UIManager.getBoolean("Menu.useMenuBarBackgroundForTopLevel"))
      {
         return undefined;
      }
      var _loc2_ = this.getMenu();
      if(_loc2_.getBackground() instanceof org.aswing.plaf.UIResource)
      {
         if(_loc2_.isTopLevelMenu())
         {
            _loc2_.setBackground(org.aswing.UIManager.getColor("MenuBar.background"));
         }
         else
         {
            _loc2_.setBackground(org.aswing.UIManager.getColor(this.getPropertyPrefix() + ".background"));
         }
      }
   }
   function isMenu()
   {
      return true;
   }
   function isTopMenu()
   {
      return this.getMenu().isTopLevelMenu();
   }
   function shouldPaintSelected()
   {
      return this.menuItem.getModel().isRollOver() || this.menuItem.isSelected();
   }
   function processKeyEvent(code)
   {
      var _loc5_ = org.aswing.MenuSelectionManager.defaultManager();
      var _loc3_;
      var _loc4_;
      if(_loc5_.isNextPageKey(code))
      {
         _loc3_ = _loc5_.getSelectedPath();
         if(_loc3_[_loc3_.length - 1] == this.menuItem)
         {
            _loc4_ = this.getMenu().getPopupMenu();
            _loc3_.push(_loc4_);
            if(_loc4_.getSubElements().length > 0)
            {
               _loc3_.push(_loc4_.getSubElements()[0]);
            }
            _loc5_.setSelectedPath(_loc3_);
         }
      }
      else
      {
         super.processKeyEvent(code);
      }
   }
   function __menuSelectionChanged()
   {
      this.menuItem.repaint();
   }
   function __menuItemRollOver()
   {
      var _loc2_ = this.getMenu();
      var _loc4_ = org.aswing.MenuSelectionManager.defaultManager();
      var _loc3_ = _loc4_.getSelectedPath();
      if(!_loc2_.isTopLevelMenu())
      {
         if(!(_loc3_.length > 0 && _loc3_[_loc3_.length - 1] == _loc2_.getPopupMenu()))
         {
            if(_loc2_.getDelay() <= 0)
            {
               this.appendPath(this.getPath(),_loc2_.getPopupMenu());
            }
            else
            {
               _loc4_.setSelectedPath(this.getPath());
               this.setupPostTimer(_loc2_);
            }
         }
      }
      else if(_loc3_.length > 0 && _loc3_[0] == _loc2_.getParent())
      {
         _loc4_.setSelectedPath([_loc2_.getParent(),_loc2_,_loc2_.getPopupMenu()]);
      }
      this.menuItem.repaint();
   }
   function __menuItemRollOut()
   {
      super.__menuItemRollOut();
   }
   function __menuItemAct()
   {
      var _loc2_ = this.getMenu();
      var _loc3_ = _loc2_.getParent();
      var _loc4_;
      if(_loc3_ != null && _loc3_ instanceof org.aswing.overflow.JMenuBar)
      {
         _loc4_ = [_loc3_,_loc2_,_loc2_.getPopupMenu()];
         org.aswing.MenuSelectionManager.defaultManager().setSelectedPath(_loc4_);
      }
      this.menuItem.repaint();
   }
   function __postTimerAct()
   {
      var _loc3_ = this.getMenu();
      var _loc2_ = org.aswing.MenuSelectionManager.defaultManager().getSelectedPath();
      if(_loc2_.length > 0 && _loc2_[_loc2_.length - 1] == _loc3_)
      {
         this.appendPath(_loc2_,_loc3_.getPopupMenu());
      }
   }
   function appendPath(path, end)
   {
      path.push(end);
      org.aswing.MenuSelectionManager.defaultManager().setSelectedPath(path);
   }
   function setupPostTimer(menu)
   {
      if(this.postTimer == null)
      {
         this.postTimer = new org.aswing.util.Timer(menu.getDelay(),false);
         this.postTimer.addActionListener(this.__postTimerAct,this);
      }
      this.postTimer.restart();
   }
}
