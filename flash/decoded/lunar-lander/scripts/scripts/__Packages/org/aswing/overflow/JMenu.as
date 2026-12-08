class org.aswing.overflow.JMenu extends org.aswing.overflow.JMenuItem
{
   var addEventListener;
   var delay;
   var getHeight;
   var getParent;
   var getWidth;
   var inUseChanged;
   var isEnabled;
   var isShowing;
   var menuInUse;
   var menuLis;
   var popupMenu;
   var setName;
   var setSelected;
   function JMenu(text, icon)
   {
      super(text,icon);
      this.setName("JMenu");
      this.delay = 200;
      this.menuInUse = false;
      this.menuLis = new Object();
      this.menuLis[org.aswing.Component.ON_DESTROY] = org.aswing.util.Delegate.create(this,this.__menuDestroied);
      this.menuLis[org.aswing.Component.ON_CREATED] = org.aswing.util.Delegate.create(this,this.__menuCreated);
      this.addEventListener(this.menuLis);
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.MenuItemUI(org.aswing.UIManager.getUI(this)));
      if(this.popupMenu != null)
      {
         this.popupMenu.updateUI();
      }
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "MenuUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicMenuUI;
   }
   function isTopLevelMenu()
   {
      if(!(this.getParent() instanceof org.aswing.overflow.JPopupMenu))
      {
         return true;
      }
      return false;
   }
   function isMenuComponent(c)
   {
      if(c == null)
      {
         return false;
      }
      if(c == this)
      {
         return true;
      }
      if(c == this.popupMenu)
      {
         return true;
      }
      var _loc6_ = this.getComponentCount();
      var _loc2_ = 0;
      var _loc3_;
      var _loc4_;
      while(_loc2_ < _loc6_)
      {
         _loc3_ = this.getComponent(_loc2_);
         if(_loc3_ == c)
         {
            return true;
         }
         if(_loc3_ instanceof org.aswing.overflow.JMenu)
         {
            _loc4_ = org.aswing.overflow.JMenu(_loc3_);
            if(_loc4_.isMenuComponent(c))
            {
               return true;
            }
         }
         _loc2_ = _loc2_ + 1;
      }
      return false;
   }
   function getPopupMenu()
   {
      this.ensurePopupMenuCreated();
      return this.popupMenu;
   }
   function addMenuItem(s)
   {
      var _loc2_ = new org.aswing.overflow.JMenuItem(s);
      this.append(_loc2_);
      return _loc2_;
   }
   function append(c)
   {
      this.getPopupMenu().append(c,undefined);
   }
   function insert(i, c)
   {
      this.getPopupMenu().insert(i,c,undefined);
   }
   function getComponentCount()
   {
      if(this.popupMenu != null)
      {
         return this.popupMenu.getComponentCount();
      }
      return 0;
   }
   function getComponent(index)
   {
      if(this.popupMenu != null)
      {
         return this.popupMenu.getComponent(index);
      }
      return null;
   }
   function remove(c)
   {
      if(this.popupMenu != null)
      {
         return this.popupMenu.remove(c);
      }
      return null;
   }
   function removeAt(i)
   {
      if(this.popupMenu != null)
      {
         return this.popupMenu.removeAt(i);
      }
      return null;
   }
   function removeAll()
   {
      if(this.popupMenu != null)
      {
         this.popupMenu.removeAll();
      }
   }
   function getDelay()
   {
      return this.delay;
   }
   function setDelay(d)
   {
      if(d < 0)
      {
         trace("/e/Delay must be a positive integer, ignored.");
         return undefined;
      }
      this.delay = d;
   }
   function isPopupMenuVisible()
   {
      return this.popupMenu != null && this.popupMenu.isVisible();
   }
   function setPopupMenuVisible(b)
   {
      var _loc4_ = this.isPopupMenuVisible();
      var _loc2_;
      if(b != _loc4_ && (this.isEnabled() || !b))
      {
         this.ensurePopupMenuCreated();
         if(b == true && this.isShowing())
         {
            _loc2_ = this.getPopupMenuOrigin();
            this.getPopupMenu().show(this,_loc2_.x,_loc2_.y);
         }
         else
         {
            this.getPopupMenu().setVisible(false);
         }
      }
   }
   function ensurePopupMenuCreated()
   {
      if(this.popupMenu == null)
      {
         this.popupMenu = new org.aswing.overflow.JPopupMenu();
         this.popupMenu.setInvoker(this);
      }
   }
   function getPopupMenuOrigin()
   {
      var _loc2_;
      if(this.getParent() instanceof org.aswing.overflow.JPopupMenu)
      {
         _loc2_ = new org.aswing.geom.Point(this.getWidth(),0);
         _loc2_.x += this.getUIPropertyNumber("Menu.submenuPopupOffsetX");
         _loc2_.y += this.getUIPropertyNumber("Menu.submenuPopupOffsetY");
      }
      else
      {
         _loc2_ = new org.aswing.geom.Point(0,this.getHeight());
         _loc2_.x += this.getUIPropertyNumber("Menu.menuPopupOffsetX");
         _loc2_.y += this.getUIPropertyNumber("Menu.menuPopupOffsetY");
      }
      return _loc2_;
   }
   function getUIPropertyNumber(name)
   {
      var _loc1_ = org.aswing.UIManager.getNumber(name);
      if(_loc1_ == null)
      {
         _loc1_ = 0;
      }
      return _loc1_;
   }
   function __menuDestroied()
   {
      if(this.popupMenu != null && this.popupMenu.isVisible())
      {
         this.popupMenu.dispose();
      }
   }
   function __menuCreated()
   {
   }
   function setInUse(b)
   {
      var _loc4_;
      var _loc2_;
      var _loc3_;
      if(this.menuInUse != b)
      {
         this.menuInUse = b;
         if(b)
         {
            this.ensurePopupMenuCreated();
         }
         _loc4_ = this.getSubElements();
         _loc2_ = 0;
         while(_loc2_ < _loc4_.length)
         {
            _loc3_ = org.aswing.MenuElement(_loc4_[_loc2_]);
            _loc3_.setInUse(b);
            _loc2_ = _loc2_ + 1;
         }
         this.inUseChanged();
      }
   }
   function menuSelectionChanged(isIncluded)
   {
      this.setSelected(isIncluded);
   }
   function getSubElements()
   {
      if(this.popupMenu == null)
      {
         return [];
      }
      return [this.popupMenu];
   }
   function getMenuComponent()
   {
      return this;
   }
}
