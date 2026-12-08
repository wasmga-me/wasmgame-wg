class org.aswing.overflow.JMenuItem extends org.aswing.AbstractButton implements org.aswing.MenuElement
{
   var accelerator;
   var click;
   var getModel;
   var menuInUse;
   var repaint;
   var revalidate;
   var setFocusable;
   var setModel;
   var setName;
   var ui;
   function JMenuItem(text, icon)
   {
      super(text,icon);
      this.setName("JMenuItem");
      this.setModel(new org.aswing.DefaultButtonModel());
      this.initFocusability();
      this.menuInUse = false;
      this.accelerator = null;
      this.updateUI();
   }
   function updateUI()
   {
      this.setUI(org.aswing.plaf.MenuItemUI(org.aswing.UIManager.getUI(this)));
   }
   function setUI(newUI)
   {
      super.setUI(newUI);
   }
   function getUIClassID()
   {
      return "MenuItemUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.basic.BasicMenuItemUI;
   }
   function getUI()
   {
      return org.aswing.plaf.MenuItemUI(this.ui);
   }
   function setAccelerator(acc)
   {
      if(this.accelerator != acc)
      {
         this.accelerator = acc;
         this.revalidate();
         this.repaint();
      }
   }
   function getAccelerator()
   {
      return this.accelerator;
   }
   function initFocusability()
   {
      this.setFocusable(false);
   }
   function getWindowOwner()
   {
      var _loc2_ = this;
      while(true)
      {
         _loc2_ = _loc2_.getParent();
         if(_loc2_ instanceof org.aswing.overflow.JPopupMenu)
         {
            _loc2_ = org.aswing.overflow.JPopupMenu(_loc2_).getInvoker();
         }
         if(_loc2_ instanceof org.aswing.JWindow)
         {
            break;
         }
         if(_loc2_ == null)
         {
            return null;
         }
      }
      return org.aswing.JWindow(_loc2_);
   }
   function inUseChanged()
   {
      var _loc2_ = this.getAccelerator();
      var _loc3_;
      if(_loc2_ != null)
      {
         _loc3_ = this.getWindowOwner().getKeyMap();
         if(_loc3_ != null)
         {
            if(this.isInUse())
            {
               _loc3_.registerKeyAction(_loc2_,this.__acceleratorAction,this);
            }
            else
            {
               _loc3_.unregisterKeyAction(_loc2_);
            }
         }
      }
   }
   function __acceleratorAction()
   {
      this.click();
   }
   function setInUse(b)
   {
      if(this.menuInUse != b)
      {
         this.menuInUse = b;
         this.inUseChanged();
      }
   }
   function isInUse()
   {
      return this.menuInUse;
   }
   function menuSelectionChanged(isIncluded)
   {
      this.getModel().setRollOver(isIncluded);
   }
   function getSubElements()
   {
      return [];
   }
   function getMenuComponent()
   {
      return this;
   }
   function processKeyEvent(code)
   {
      this.getUI().processKeyEvent(code);
   }
}
