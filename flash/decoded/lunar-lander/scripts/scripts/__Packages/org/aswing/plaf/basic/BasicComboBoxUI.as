class org.aswing.plaf.basic.BasicComboBoxUI extends org.aswing.plaf.ComboBoxUI implements org.aswing.LayoutManager
{
   var arrowLightColor;
   var arrowShadowColor;
   var box;
   var boxListener;
   var containerListener;
   var dropDownButton;
   var dropDownListener;
   var editorListener;
   var listListener;
   var maskMC;
   var mcPane;
   var mouseListener;
   var moveDir;
   var oldRequestFocusMethod;
   var popupDestinationY;
   var popupTimer;
   var scollPane;
   function BasicComboBoxUI()
   {
      super();
   }
   function installUI(c)
   {
      this.box = org.aswing.JComboBox(c);
      this.installDefaults();
      this.installComponents();
      this.installListeners();
   }
   function uninstallUI(c)
   {
      this.box = org.aswing.JComboBox(c);
      this.uninstallDefaults();
      this.uninstallComponents();
      this.uninstallListeners();
   }
   function installDefaults()
   {
      var _loc2_ = "ComboBox.";
      org.aswing.LookAndFeel.installBorder(this.box,_loc2_ + "border");
      org.aswing.LookAndFeel.installColorsAndFont(this.box,_loc2_ + "background",_loc2_ + "foreground",_loc2_ + "font");
      org.aswing.LookAndFeel.installBasicProperties(this.box,_loc2_);
      this.arrowShadowColor = org.aswing.UIManager.getColor("ComboBox.arrowShadowColor");
      this.arrowLightColor = org.aswing.UIManager.getColor("ComboBox.arrowLightColor");
      this.box.setLayout(this);
   }
   function uninstallDefaults()
   {
      org.aswing.LookAndFeel.uninstallBorder(this.box);
   }
   function installComponents()
   {
      this.dropDownButton = this.createDropDownButton();
      this.box.append(this.dropDownButton);
      this.oldRequestFocusMethod = this.box.requestFocus;
      this.box.requestFocus = org.aswing.util.Delegate.create(this,this.__requestFocus);
   }
   function uninstallComponents()
   {
      this.box.remove(this.dropDownButton);
      this.box.requestFocus = this.oldRequestFocusMethod;
   }
   function installListeners()
   {
      this.dropDownListener = new Object();
      this.dropDownListener[org.aswing.Component.ON_ACT] = org.aswing.util.Delegate.create(this,this.__onDropDownPressed);
      this.dropDownListener[org.aswing.Component.ON_PRESS] = org.aswing.util.Delegate.create(this,this.__onDropDownPressed);
      this.dropDownListener[org.aswing.Component.ON_KEY_DOWN] = org.aswing.util.Delegate.create(this,this.__onKeyDownFromEditor);
      this.dropDownButton.addEventListener(this.dropDownListener);
      this.mouseListener = {onMouseDown:org.aswing.util.Delegate.create(this,this.__onMouseDown)};
      this.listListener = new Object();
      this.listListener[org.aswing.overflow.JList.ON_ITEM_RELEASE] = this.listListener[org.aswing.overflow.JList.ON_ITEM_RELEASEOUTSIDE] = org.aswing.util.Delegate.create(this,this.__listItemReleased);
      this.listListener[org.aswing.overflow.JList.ON_KEY_DOWN] = org.aswing.util.Delegate.create(this,this.__onKeyDownFromList);
      this.getPopupList().addEventListener(this.listListener);
      this.boxListener = this.box.addEventListener(org.aswing.Component.ON_PRESS,this.__onDropDownPressed,this);
      this.popupTimer = new org.aswing.util.Timer(40);
      this.popupTimer.addActionListener(this.__movePopup,this);
      this.containerListener = new Object();
      this.containerListener[org.aswing.Container.ON_COM_ADDED] = org.aswing.util.Delegate.create(this,this.__onChildAdded);
      this.containerListener[org.aswing.Container.ON_COM_REMOVED] = org.aswing.util.Delegate.create(this,this.__onChildRemoved);
      this.box.addEventListener(this.containerListener);
      this.editorListener = new Object();
      this.editorListener[org.aswing.Component.ON_KEY_DOWN] = org.aswing.util.Delegate.create(this,this.__onKeyDownFromEditor);
      if(this.box.getEditor().getEditorComponent() != undefined)
      {
         this.box.getEditor().getEditorComponent().addEventListener(this.editorListener);
      }
   }
   function uninstallListeners()
   {
      this.dropDownButton.removeEventListener(this.dropDownListener);
      this.getPopupList().removeEventListener(this.listListener);
      this.box.removeEventListener(this.boxListener);
      this.popupTimer.stop();
      this.popupTimer = null;
   }
   function paintBackGround(c, g, b)
   {
      var _loc2_;
      if(c.isOpaque())
      {
         _loc2_ = c.getBackground() != null ? c.getBackground() : org.aswing.ASColor.WHITE;
         if(!this.box.isEnabled())
         {
            _loc2_ = _loc2_.darker();
         }
         g.fillRectangle(new org.aswing.graphics.SolidBrush(_loc2_),b.x,b.y,b.width,b.height);
      }
   }
   function __requestFocus()
   {
   }
   function createDropDownButton()
   {
      var _loc2_ = new org.aswing.JButton(new org.aswing.plaf.basic.icon.ArrowIcon(1.5707963267948966,8,this.box.getBackground(),this.arrowLightColor,this.arrowShadowColor,this.box.getBackground()));
      _loc2_.setPreferredSize(16,16);
      return _loc2_;
   }
   function getScollPane()
   {
      if(this.scollPane == null)
      {
         this.scollPane = new org.aswing.JScrollPane(this.getPopupList());
         this.scollPane.setBorder(new org.aswing.border.LineBorder());
         this.scollPane.setOpaque(true);
      }
      return this.scollPane;
   }
   function getPopupList()
   {
      return this.box.getPopupList();
   }
   function viewPopup()
   {
      var _loc4_ = this.getScollPane();
      var _loc9_;
      var _loc8_;
      var _loc6_;
      var _loc2_;
      var _loc3_;
      var _loc5_;
      var _loc10_;
      var _loc7_;
      var _loc11_;
      if(this.mcPane == null || !this.mcPane.contains(_loc4_))
      {
         this.mcPane = new org.aswing.MCPanel(this.box.getComponentRootAncestorMovieClip(),10000,10000);
         this.mcPane.append(_loc4_);
         _loc9_ = this.mcPane.getPanelMC();
         _loc8_ = this.box.getWidth();
         if(this.box.getListCellFactory().isAllCellHasSameHeight())
         {
            _loc6_ = this.box.getListCellFactory().getCellHeight();
         }
         else
         {
            _loc6_ = this.box.getPreferredSize().height;
         }
         _loc2_ = Math.min(this.box.getItemCount(),this.box.getMaximumRowCount()) * _loc6_;
         _loc3_ = this.getScollPane().getInsets();
         _loc2_ += _loc3_.top + _loc3_.bottom;
         _loc3_ = this.getPopupList().getInsets();
         _loc2_ += _loc3_.top + _loc3_.bottom;
         _loc4_.setSize(_loc8_,_loc2_);
         _loc5_ = this.startMoveToView(_loc2_);
         Mouse.removeListener(this.mouseListener);
         Mouse.addListener(this.mouseListener);
         this.dropDownButton.setTriggerEnabled(false);
         this.box.setTriggerEnabled(false);
         _loc10_ = _loc4_;
         _loc7_ = MovieClip(_loc10_.root_mc);
         this.maskMC = org.aswing.ElementCreater.getInstance().createMC(_loc9_,"comb_pop_mask");
         if(_loc7_ != undefined)
         {
            _loc11_ = new org.aswing.graphics.Graphics(this.maskMC);
            this.maskMC._parent.globalToLocal(_loc5_);
            _loc11_.fillRectangle(new org.aswing.graphics.SolidBrush(0),_loc5_.x,_loc5_.y,_loc8_,_loc2_);
            _loc7_.setMask(this.maskMC);
            this.getPopupList().requestFocus();
         }
         else
         {
            trace("Mask popup list failed!");
            this.maskMC.removeMovieClip();
            this.maskMC = null;
         }
      }
   }
   function hidePopup()
   {
      this.mcPane.remove(this.getScollPane());
      this.maskMC.unloadMovie();
      this.maskMC.removeMovieClip();
      this.maskMC = null;
      Mouse.removeListener(this.mouseListener);
      this.dropDownButton.setTriggerEnabled(true);
      this.box.setTriggerEnabled(true);
      this.popupTimer.stop();
      this.returnFocusFromListToCombobox();
   }
   function startMoveToView(height)
   {
      var _loc7_ = this.getScollPane();
      var _loc3_ = height;
      var _loc2_ = this.box.componentToGlobal(new org.aswing.geom.Point(0,this.box.getHeight()));
      var _loc4_ = new org.aswing.geom.Point(_loc2_.x,_loc2_.y - this.box.getHeight() - _loc3_);
      var _loc6_ = org.aswing.ASWingUtils.getVisibleMaximizedBounds();
      var _loc5_ = _loc6_.y + _loc6_.height - _loc2_.y - _loc3_;
      var _loc9_ = _loc4_.y - _loc6_.y;
      var _loc8_;
      if(_loc5_ > 0 || _loc5_ < 0 && _loc9_ < 0 && _loc5_ > _loc9_)
      {
         this.moveDir = 1;
         this.popupDestinationY = _loc2_.y;
         _loc7_.setGlobalLocation(_loc2_.x,this.popupDestinationY - _loc3_);
         _loc8_ = _loc2_;
      }
      else
      {
         this.moveDir = -1;
         this.popupDestinationY = _loc4_.y;
         _loc7_.setGlobalLocation(_loc4_.x,this.popupDestinationY + _loc3_);
         _loc8_ = _loc4_;
      }
      this.popupTimer.restart();
      return new org.aswing.geom.Point(_loc8_);
   }
   function setComboBoxValueFromListSelection()
   {
      var _loc2_ = this.getPopupList().getSelectedValue();
      this.box.setSelectedItem(_loc2_);
   }
   function __movePopup()
   {
      var _loc4_ = this.getScollPane();
      var _loc5_ = _loc4_.getHeight();
      var _loc7_ = 10;
      var _loc6_ = 3;
      var _loc2_ = 50;
      if(_loc5_ < _loc2_ * _loc6_)
      {
         _loc2_ = Math.ceil(_loc5_ / _loc6_);
      }
      else if(_loc5_ > _loc2_ * _loc7_)
      {
         _loc2_ = Math.ceil(_loc5_ / _loc7_);
      }
      var _loc3_ = _loc4_.getGlobalLocation();
      if(Math.abs(this.popupDestinationY - _loc3_.y) < _loc2_)
      {
         _loc3_.y = this.popupDestinationY;
         _loc4_.setGlobalLocation(_loc3_);
         this.popupTimer.stop();
         this.getPopupList().ensureIndexIsVisible(this.getPopupList().getSelectedIndex());
         this.getPopupList().requestFocus();
      }
      else if(this.moveDir > 0)
      {
         _loc3_.y += _loc2_;
         _loc4_.setGlobalLocation(_loc3_);
      }
      else
      {
         _loc3_.y -= _loc2_;
         _loc4_.setGlobalLocation(_loc3_);
      }
      _loc4_.revalidate();
      updateAfterEvent();
   }
   function __listItemReleased()
   {
      this.hidePopup();
      this.setComboBoxValueFromListSelection();
   }
   function __onDropDownPressed()
   {
      if(!this.isPopupVisible(this.box))
      {
         this.setPopupVisible(this.box,true);
      }
   }
   function __onMouseDown()
   {
      if(this.popupTimer.isRunning() || !this.getScollPane().hitTestMouse())
      {
         this.hidePopup();
      }
   }
   function __onChildAdded(source, com)
   {
      if(com == this.box.getEditor().getEditorComponent())
      {
         com.addEventListener(this.editorListener);
      }
   }
   function __onChildRemoved(source, com)
   {
      if(com == this.box.getEditor().getEditorComponent())
      {
         com.removeEventListener(this.editorListener);
      }
   }
   function __onKeyDownFromEditor()
   {
      if(!this.box.isEnabled())
      {
         return undefined;
      }
      if(Key.getCode() == 40)
      {
         org.aswing.FocusManager.getCurrentManager().setTraversing(true);
         this.setPopupVisible(this.box,true);
      }
   }
   function __onKeyDownFromList()
   {
      if(Key.getCode() == 13)
      {
         this.setPopupVisible(this.box,false);
         this.setComboBoxValueFromListSelection();
      }
      else if(Key.getCode() == 8 || Key.getCode() == 27)
      {
         this.setPopupVisible(this.box,false);
         this.getPopupList().setSelectedValue(this.box.getSelectedItem());
      }
   }
   function returnFocusFromListToCombobox()
   {
      if(this.dropDownButton.hitTestMouse())
      {
         this.dropDownButton.requestFocus();
         if(this.dropDownButton.isFocusOwner())
         {
            return undefined;
         }
      }
      var _loc2_ = this.box.getEditor().getEditorComponent();
      if(_loc2_.isEnabled())
      {
         _loc2_.requestFocus();
         if(_loc2_.isFocusOwner())
         {
            return undefined;
         }
      }
      this.dropDownButton.requestFocus();
      if(!this.dropDownButton.isFocusOwner())
      {
         this.box.transferFocus();
      }
   }
   function setPopupVisible(c, v)
   {
      if(v)
      {
         this.viewPopup();
      }
      else
      {
         this.hidePopup();
      }
   }
   function isPopupVisible(c)
   {
      return this.getScollPane().isShowing();
   }
   function isFocusTraversable(c)
   {
      return false;
   }
   function addLayoutComponent(comp, constraints)
   {
   }
   function removeLayoutComponent(comp)
   {
   }
   function preferredLayoutSize(target)
   {
      var _loc4_ = this.box.getInsets();
      var _loc5_ = this.getPopupList().getPreferredSize();
      var _loc6_ = _loc5_.width;
      var _loc3_ = this.box.getEditor().getEditorComponent().getPreferredSize().height;
      var _loc2_ = this.dropDownButton.getPreferredSize();
      _loc2_.width += _loc6_;
      if(_loc3_ > _loc2_.height)
      {
         _loc2_.height = _loc3_;
      }
      return _loc4_.getOutsideSize(_loc2_);
   }
   function minimumLayoutSize(target)
   {
      return this.box.getInsets().getOutsideSize(this.dropDownButton.getPreferredSize());
   }
   function maximumLayoutSize(target)
   {
      return new org.aswing.geom.Dimension(1.7976931348623157e+308,1.7976931348623157e+308);
   }
   function layoutContainer(target)
   {
      var _loc3_ = target.getSize();
      var _loc2_ = target.getInsets();
      var _loc5_ = _loc2_.top;
      var _loc9_ = _loc3_.height - _loc2_.bottom;
      var _loc8_ = _loc2_.left;
      var _loc7_ = _loc3_.width - _loc2_.right;
      var _loc6_ = _loc3_.height - _loc2_.top - _loc2_.bottom;
      var _loc4_ = this.dropDownButton.getPreferredSize();
      this.dropDownButton.setSize(_loc4_.width,_loc6_);
      this.dropDownButton.setLocation(_loc7_ - _loc4_.width,_loc5_);
      this.box.getEditor().getEditorComponent().setLocation(_loc8_,_loc5_);
      this.box.getEditor().getEditorComponent().setSize(_loc3_.width - _loc2_.left - _loc2_.right - _loc4_.width,_loc6_);
   }
   function getLayoutAlignmentX(target)
   {
      return 0.5;
   }
   function getLayoutAlignmentY(target)
   {
      return 0.5;
   }
   function invalidateLayout(target)
   {
   }
}
