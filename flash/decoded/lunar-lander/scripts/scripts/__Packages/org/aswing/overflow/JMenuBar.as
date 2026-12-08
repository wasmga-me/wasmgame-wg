class org.aswing.overflow.JMenuBar extends org.aswing.Container implements org.aswing.MenuElement
{
   var addEventListener;
   var append;
   var getComponent;
   var getComponentCount;
   var getIndex;
   var layout;
   var menuBarLis;
   var menuInUse;
   var selectionModel;
   var ui;
   function JMenuBar()
   {
      super();
      this.setSelectionModel(new org.aswing.DefaultSingleSelectionModel());
      this.layout = undefined;
      this.menuInUse = false;
      this.menuBarLis = new Object();
      this.menuBarLis[org.aswing.Component.ON_DESTROY] = org.aswing.util.Delegate.create(this,this.__menuBarDestroied);
      this.menuBarLis[org.aswing.Component.ON_CREATED] = org.aswing.util.Delegate.create(this,this.__menuBarCreated);
      this.menuBarLis[org.aswing.Container.ON_COM_ADDED] = org.aswing.util.Delegate.create(this,this.__menuBarChildAdd);
      this.menuBarLis[org.aswing.Container.ON_COM_REMOVED] = org.aswing.util.Delegate.create(this,this.__menuBarChildRemove);
      this.addEventListener(this.menuBarLis);
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.MenuBarUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "MenuBarUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicMenuBarUI;
   }
   function getUI()
   {
      return org.aswing.plaf.MenuBarUI(this.ui);
   }
   function addMenu(menu)
   {
      this.append(menu);
      return menu;
   }
   function getMenu(index)
   {
      var _loc2_ = this.getComponent(index);
      if(_loc2_ instanceof org.aswing.overflow.JMenu)
      {
         return org.aswing.overflow.JMenu(_loc2_);
      }
      return null;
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
   function menuSelectionChanged(isIncluded)
   {
   }
   function __menuBarDestroied()
   {
      this.setInUse(false);
   }
   function __menuBarCreated()
   {
      this.setInUse(true);
   }
   function __menuBarChildAdd(source, child)
   {
      if(child instanceof org.aswing.MenuElement)
      {
         org.aswing.MenuElement(child).setInUse(this.isInUse());
      }
   }
   function __menuBarChildRemove(source, child)
   {
      if(child instanceof org.aswing.MenuElement)
      {
         org.aswing.MenuElement(child).setInUse(false);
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
}
