class org.aswing.plaf.basic.BasicListUI extends org.aswing.plaf.ListUI
{
   var doSelectionWhenRelease;
   var list;
   var listListener;
   var paintFocusedCell;
   var paintFocusedIndex;
   var pressedCtrl;
   var pressedIndex;
   var pressedShift;
   function BasicListUI()
   {
      super();
   }
   function installUI(c)
   {
      this.list = org.aswing.overflow.JList(c);
      this.installDefaults(this.list);
      this.installListeners(this.list);
   }
   function installDefaults(c)
   {
      var _loc2_ = "List.";
      org.aswing.LookAndFeel.installColorsAndFont(c,_loc2_ + "background",_loc2_ + "foreground",_loc2_ + "font");
      org.aswing.LookAndFeel.installBorder(c,"List.border");
      org.aswing.LookAndFeel.installBasicProperties(c,_loc2_);
      var _loc4_ = this.list.getSelectionBackground();
      if(_loc4_ === undefined || _loc4_ instanceof org.aswing.plaf.UIResource)
      {
         this.list.setSelectionBackground(org.aswing.UIManager.getColor("List.selectionBackground"));
      }
      var _loc3_ = this.list.getSelectionForeground();
      if(_loc3_ === undefined || _loc3_ instanceof org.aswing.plaf.UIResource)
      {
         this.list.setSelectionForeground(org.aswing.UIManager.getColor("List.selectionForeground"));
      }
   }
   function installListeners(c)
   {
      this.listListener = new Object();
      this.listListener[org.aswing.overflow.JList.ON_ITEM_PRESS] = org.aswing.util.Delegate.create(this,this.__onItemPress);
      this.listListener[org.aswing.overflow.JList.ON_ITEM_RELEASE] = org.aswing.util.Delegate.create(this,this.__onItemRelease);
      this.listListener[org.aswing.overflow.JList.ON_KEY_DOWN] = org.aswing.util.Delegate.create(this,this.__onKeyDown);
      this.listListener[org.aswing.overflow.JList.ON_FOCUS_LOST] = org.aswing.util.Delegate.create(this,this.__onFocusLost);
      this.listListener[org.aswing.overflow.JList.ON_SELECTION_CHANGED] = org.aswing.util.Delegate.create(this,this.__onSelectionChanged);
      this.listListener[org.aswing.overflow.JList.ON_MOUSE_WHEEL] = org.aswing.util.Delegate.create(this,this.__onMouseWheel);
      this.list.addEventListener(this.listListener);
   }
   function uninstallUI(c)
   {
      var _loc2_ = org.aswing.overflow.JList(c);
      this.uninstallDefaults(_loc2_);
      this.uninstallListeners(_loc2_);
   }
   function uninstallDefaults(p)
   {
      org.aswing.LookAndFeel.uninstallBorder(p);
   }
   function uninstallListeners(p)
   {
      this.list.removeEventListener(this.listListener);
   }
   function paintFocus(c, g)
   {
      super.paintFocus(c,g);
      this.paintCurrentCellFocus();
   }
   function clearFocus(c)
   {
      super.clearFocus(c);
      this.clearCellFocusGraphics();
   }
   function paintCurrentCellFocus()
   {
      this.paintCellFocus(this.paintFocusedCell.getCellComponent());
   }
   function paintCellFocusWithIndex(index)
   {
      this.clearCellFocusGraphics();
      if(index < 0 || index >= this.list.getModel().getSize())
      {
         return undefined;
      }
      this.paintFocusedCell = this.list.getCellByIndex(index);
      this.paintFocusedIndex = index;
      if(this.list.isFocusOwner() && org.aswing.FocusManager.getCurrentManager().isTraversing())
      {
         this.paintCellFocus(this.paintFocusedCell.getCellComponent());
      }
   }
   function paintCellFocus(cellComponent)
   {
      super.paintFocus(cellComponent,cellComponent.getFocusGraphics());
   }
   function clearCellFocusGraphics()
   {
      this.paintFocusedCell.getCellComponent().clearFocusGraphics();
   }
   function getIntervalSelectionKey()
   {
      return 16;
   }
   function getAdditionSelectionKey()
   {
      return 17;
   }
   function __onMouseWheel(source, delta)
   {
      if(!this.list.isEnabled())
      {
         return undefined;
      }
      var _loc2_ = this.list.getViewPosition();
      _loc2_.y -= delta * this.list.getVerticalUnitIncrement();
      this.list.setViewPosition(_loc2_);
   }
   function __onFocusLost()
   {
      this.clearCellFocusGraphics();
   }
   function __onKeyDown()
   {
      if(!this.list.isEnabled())
      {
         return undefined;
      }
      var _loc3_ = Key.getCode();
      var _loc4_ = 0;
      if(_loc3_ == 38 || _loc3_ == 40 || _loc3_ == 32)
      {
         org.aswing.FocusManager.getCurrentManager().setTraversing(true);
      }
      if(_loc3_ == 38)
      {
         _loc4_ = -1;
      }
      else if(_loc3_ == 40)
      {
         _loc4_ = 1;
      }
      if(this.paintFocusedIndex == undefined)
      {
         this.paintFocusedIndex = this.list.getSelectedIndex();
      }
      if(this.paintFocusedIndex < -1)
      {
         this.paintFocusedIndex = -1;
      }
      else if(this.paintFocusedIndex > this.list.getModel().getSize())
      {
         this.paintFocusedIndex = this.list.getModel().getSize();
      }
      var _loc2_ = this.paintFocusedIndex + _loc4_;
      if(_loc3_ == 36)
      {
         _loc2_ = 0;
      }
      else if(_loc3_ == 35)
      {
         _loc2_ = this.list.getModel().getSize() - 1;
      }
      if(_loc2_ < 0 || _loc2_ >= this.list.getModel().getSize())
      {
         return undefined;
      }
      var _loc5_;
      if(_loc4_ != 0 || (_loc3_ == 36 || _loc3_ == 35))
      {
         if(Key.isDown(this.getIntervalSelectionKey()))
         {
            _loc5_ = this.list.getAnchorSelectionIndex();
            if(_loc5_ < 0)
            {
               _loc5_ = _loc2_;
            }
            this.list.setSelectionInterval(_loc5_,_loc2_);
         }
         else if(!Key.isDown(this.getAdditionSelectionKey()))
         {
            this.list.setSelectionInterval(_loc2_,_loc2_);
         }
         this.paintCellFocusWithIndex(_loc2_);
         this.list.ensureIndexIsVisible(_loc2_);
      }
      else if(_loc3_ == 32)
      {
         this.list.addSelectionInterval(_loc2_,_loc2_);
         this.paintCellFocusWithIndex(_loc2_);
         this.list.ensureIndexIsVisible(_loc2_);
      }
   }
   function __onSelectionChanged()
   {
      this.paintCellFocusWithIndex(this.list.getLeadSelectionIndex());
   }
   function __onItemPress(source, value, cell)
   {
      var _loc2_ = this.list.getItemIndexByCell(cell);
      this.pressedIndex = _loc2_;
      this.pressedCtrl = Key.isDown(this.getAdditionSelectionKey());
      this.pressedShift = Key.isDown(this.getIntervalSelectionKey());
      this.doSelectionWhenRelease = false;
      if(this.list.getSelectionMode() == org.aswing.overflow.JList.MULTIPLE_SELECTION)
      {
         if(this.list.isSelectedIndex(_loc2_))
         {
            this.doSelectionWhenRelease = true;
         }
         else
         {
            this.doSelection();
         }
      }
      else
      {
         this.list.setSelectionInterval(_loc2_,_loc2_);
      }
   }
   function doSelection()
   {
      var _loc2_ = this.pressedIndex;
      var _loc3_;
      if(this.pressedShift)
      {
         _loc3_ = this.list.getAnchorSelectionIndex();
         if(_loc3_ < 0)
         {
            _loc3_ = _loc2_;
         }
         this.list.setSelectionInterval(_loc3_,_loc2_);
      }
      else if(this.pressedCtrl)
      {
         if(!this.list.isSelectedIndex(_loc2_))
         {
            this.list.addSelectionInterval(_loc2_,_loc2_);
         }
         else
         {
            this.list.removeSelectionInterval(_loc2_,_loc2_);
         }
      }
      else
      {
         this.list.setSelectionInterval(_loc2_,_loc2_);
      }
   }
   function __onItemRelease(source, value, cell)
   {
      if(this.doSelectionWhenRelease)
      {
         this.doSelection();
         this.doSelectionWhenRelease = false;
      }
   }
}
