class org.aswing.overflow.JPopupMenu extends org.aswing.Container implements org.aswing.MenuElement
{
   var addEventListener;
   var append;
   var childLis;
   var getComponent;
   var getComponentCount;
   var getIndex;
   var invoker;
   var layout;
   var menuInUse;
   var popup;
   var selectionModel;
   var setName;
   var ui;
   static var popupLis;
   static var popupMenuMouseLis;
   static var showingMenuPopups;
   function JPopupMenu()
   {
      super();
      this.setName("JPopupMenu");
      this.menuInUse = false;
      if(popupMenuMouseLis == null)
      {
         popupMenuMouseLis = {onMouseDown:org.aswing.util.Delegate.create(org.aswing.overflow.JPopupMenu,__popupMenuMouseDown)};
         Mouse.addListener(popupMenuMouseLis);
         showingMenuPopups = new Array();
         popupLis = new Object();
         popupLis[org.aswing.overflow.JPopup.ON_WINDOW_OPENED] = org.aswing.util.Delegate.create(org.aswing.overflow.JPopupMenu,this.__popupShown);
         popupLis[org.aswing.overflow.JPopup.ON_WINDOW_CLOSED] = org.aswing.util.Delegate.create(org.aswing.overflow.JPopupMenu,this.__popupClosed);
      }
      this.layout = undefined;
      this.setSelectionModel(new org.aswing.DefaultSingleSelectionModel());
      this.popup = new org.aswing.overflow.JPopup();
      this.popup.setLayout(new org.aswing.WindowLayout());
      this.popup.append(this,org.aswing.WindowLayout.CONTENT);
      this.popup.addEventListener(popupLis);
      this.childLis = new Object();
      this.childLis[org.aswing.Container.ON_COM_ADDED] = org.aswing.util.Delegate.create(this,this.__popMenuChildAdd);
      this.childLis[org.aswing.Container.ON_COM_REMOVED] = org.aswing.util.Delegate.create(this,this.__popMenuChildRemove);
      this.addEventListener(this.childLis);
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.PopupMenuUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "PopupMenuUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicPopupMenuUI;
   }
   function getUI()
   {
      return org.aswing.plaf.PopupMenuUI(this.ui);
   }
   function addMenuItem(s)
   {
      var _loc2_ = new org.aswing.overflow.JMenuItem(s);
      this.append(_loc2_);
      return _loc2_;
   }
   function getSelectionModel()
   {
      return this.selectionModel;
   }
   function setSelectionModel(model)
   {
      this.selectionModel = model;
   }
   function setSelected(sel)
   {
      var _loc3_ = this.getSelectionModel();
      var _loc2_ = this.getIndex(sel);
      _loc3_.setSelectedIndex(_loc2_);
   }
   function isSelected()
   {
      return this.selectionModel.isSelected();
   }
   function setVisible(b)
   {
      if(b == this.isVisible())
      {
         return undefined;
      }
      var _loc2_;
      var _loc4_;
      if(b == false)
      {
         this.getSelectionModel().clearSelection();
      }
      else if(this.isPopupMenu())
      {
         _loc2_ = this.getSubElements();
         if(_loc2_.length > 0)
         {
            _loc4_ = [this,_loc2_[0]];
            org.aswing.MenuSelectionManager.defaultManager().setSelectedPath(_loc4_);
         }
         else
         {
            org.aswing.MenuSelectionManager.defaultManager().setSelectedPath([this]);
         }
      }
      this.popup.changeOwner(org.aswing.ASWingUtils.getOwnerAncestor(this.invoker));
      if(b)
      {
         this.popup.setVisible(true);
         if(this.isPopupMenu())
         {
            this.setInUse(true);
         }
      }
      else
      {
         this.popup.dispose();
         if(this.isPopupMenu())
         {
            this.setInUse(false);
         }
      }
   }
   function isVisible()
   {
      return this.popup.isVisible();
   }
   function getInvoker()
   {
      return this.invoker;
   }
   function setInvoker(invoker)
   {
      var _loc2_ = this.invoker;
      this.invoker = invoker;
      this.popup.changeOwner(org.aswing.ASWingUtils.getOwnerAncestor(invoker));
   }
   function show(invoker, x, y)
   {
      this.setInvoker(invoker);
      var _loc2_ = invoker.getGlobalLocation();
      if(_loc2_ == null)
      {
         _loc2_ = new org.aswing.geom.Point(x,y);
      }
      else
      {
         _loc2_.move(x,y);
      }
      this.pack();
      this.setVisible(true);
      this.adjustPopupLocationToFitScreen(_loc2_);
      this.popup.setGlobalLocation(_loc2_);
   }
   function pack()
   {
      this.popup.pack();
   }
   function dispose()
   {
      this.popup.dispose();
      if(this.isPopupMenu())
      {
         this.setInUse(false);
      }
   }
   function getRootPopupMenu()
   {
      var _loc2_ = this;
      while(_loc2_ != null && _loc2_.isPopupMenu() != true && _loc2_.getInvoker() != null && _loc2_.getInvoker().getParent() != null && _loc2_.getInvoker().getParent() instanceof org.aswing.overflow.JPopupMenu)
      {
         _loc2_ = org.aswing.overflow.JPopupMenu(_loc2_.getInvoker().getParent());
      }
      return _loc2_;
   }
   function isSubPopupMenu(popupMenu)
   {
      var _loc7_ = this.getComponentCount();
      var _loc2_ = 0;
      var _loc4_;
      var _loc5_;
      var _loc3_;
      while(_loc2_ < _loc7_)
      {
         _loc4_ = this.getComponent(_loc2_);
         if(_loc4_ instanceof org.aswing.overflow.JMenu)
         {
            _loc5_ = org.aswing.overflow.JMenu(_loc4_);
            _loc3_ = _loc5_.getPopupMenu();
            if(_loc3_ == popupMenu)
            {
               return true;
            }
            if(_loc3_.isSubPopupMenu(popupMenu))
            {
               return true;
            }
         }
         _loc2_ = _loc2_ + 1;
      }
      return false;
   }
   function isPopupMenu()
   {
      return this.invoker != null && !(this.invoker instanceof org.aswing.overflow.JMenu);
   }
   function adjustPopupLocationToFitScreen(gp)
   {
      var _loc3_ = org.aswing.ASWingUtils.getVisibleMaximizedBounds();
      if(gp.x + this.popup.getWidth() > _loc3_.x + _loc3_.width)
      {
         gp.x -= this.popup.getWidth();
      }
      if(gp.x < _loc3_.x)
      {
         gp.x = _loc3_.x;
      }
      if(gp.y + this.popup.getHeight() > _loc3_.y + _loc3_.height)
      {
         gp.y -= this.popup.getHeight();
      }
      if(gp.y < _loc3_.y)
      {
         gp.y = _loc3_.y;
      }
      return gp;
   }
   function __popMenuChildAdd(source, child)
   {
      if(child instanceof org.aswing.MenuElement)
      {
         org.aswing.MenuElement(child).setInUse(this.isInUse());
      }
   }
   function __popMenuChildRemove(source, child)
   {
      if(child instanceof org.aswing.MenuElement)
      {
         org.aswing.MenuElement(child).setInUse(false);
      }
   }
   function menuSelectionChanged(isIncluded)
   {
      var _loc2_;
      if(this.invoker instanceof org.aswing.overflow.JMenu)
      {
         _loc2_ = org.aswing.overflow.JMenu(this.invoker);
         if(isIncluded)
         {
            _loc2_.setPopupMenuVisible(true);
         }
         else
         {
            _loc2_.setPopupMenuVisible(false);
         }
      }
      if(this.isPopupMenu() && !isIncluded)
      {
         this.setVisible(false);
      }
   }
   function getSubElements()
   {
      var _loc4_ = new Array();
      var _loc2_ = 0;
      var _loc3_;
      while(_loc2_ < this.getComponentCount())
      {
         _loc3_ = this.getComponent(_loc2_);
         if(_loc3_ instanceof org.aswing.MenuElement)
         {
            _loc4_.push(_loc3_);
         }
         _loc2_ = _loc2_ + 1;
      }
      return _loc4_;
   }
   function getMenuComponent()
   {
      return this;
   }
   function processKeyEvent(code)
   {
      this.getUI().processKeyEvent(code);
   }
   function setInUse(b)
   {
      var _loc4_;
      var _loc2_;
      var _loc3_;
      if(this.menuInUse != b)
      {
         this.menuInUse = b;
         _loc4_ = this.getSubElements();
         _loc2_ = 0;
         while(_loc2_ < _loc4_.length)
         {
            _loc3_ = org.aswing.MenuElement(_loc4_[_loc2_]);
            _loc3_.setInUse(b);
            _loc2_ = _loc2_ + 1;
         }
      }
   }
   function isInUse()
   {
      return this.menuInUse;
   }
   static function __popupMenuMouseDown()
   {
      var _loc4_ = false;
      var _loc3_ = showingMenuPopups;
      var _loc5_ = _loc3_.length > 0;
      var _loc1_ = 0;
      var _loc2_;
      while(_loc1_ < _loc3_.length)
      {
         _loc2_ = org.aswing.overflow.JPopup(_loc3_[_loc1_]);
         if(_loc2_.hitTestMouse())
         {
            _loc4_ = true;
            break;
         }
         _loc1_ = _loc1_ + 1;
      }
      if(_loc5_ && !_loc4_)
      {
         org.aswing.MenuSelectionManager.defaultManager().clearSelectedPath();
      }
   }
   function __popupShown(source)
   {
      showingMenuPopups.push(source);
   }
   function __popupClosed(source)
   {
      org.aswing.util.ArrayUtils.removeFromArray(showingMenuPopups,source);
   }
}
