class org.aswing.AbstractButton extends org.aswing.Component
{
   var action;
   var addEventListener;
   var createEventObj;
   var defaultIcon;
   var defaultMargin;
   var disabledIcon;
   var disabledSelectedIcon;
   var dispatchEvent;
   var fireActionEvent;
   var fireStateChanged;
   var horizontalAlignment;
   var horizontalTextPosition;
   var iconTextGap;
   var invalidate;
   var isEnabled;
   var margin;
   var model;
   var modelSelectionListener;
   var modelStateListener;
   var paintBorder;
   var pressedIcon;
   var removeEventListener;
   var repaint;
   var revalidate;
   var rolloverEnabled;
   var rolloverIcon;
   var rolloverSelectedIcon;
   var selectedIcon;
   var setName;
   var text;
   var ui;
   var uninstallIconWhenNextPaint;
   var verticalAlignment;
   var verticalTextPosition;
   static var ON_STATE_CHANGED = "onStateChanged";
   static var ON_SELECTION_CHANGED = "onSelectionChanged";
   static var CENTER = org.aswing.ASWingConstants.CENTER;
   static var TOP = org.aswing.ASWingConstants.TOP;
   static var LEFT = org.aswing.ASWingConstants.LEFT;
   static var BOTTOM = org.aswing.ASWingConstants.BOTTOM;
   static var RIGHT = org.aswing.ASWingConstants.RIGHT;
   static var HORIZONTAL = org.aswing.ASWingConstants.HORIZONTAL;
   static var VERTICAL = org.aswing.ASWingConstants.VERTICAL;
   function AbstractButton(text, icon)
   {
      super();
      if(text instanceof org.aswing.Icon)
      {
         icon = org.aswing.Icon(text);
         text = null;
      }
      this.setName("AbstractButton");
      this.paintBorder = true;
      this.rolloverEnabled = false;
      this.verticalAlignment = CENTER;
      this.horizontalAlignment = CENTER;
      this.verticalTextPosition = CENTER;
      this.horizontalTextPosition = RIGHT;
      this.iconTextGap = 2;
      this.setText(text);
      this.setIcon(icon);
   }
   function getModel()
   {
      return this.model;
   }
   function setModel(newModel)
   {
      var _loc2_ = this.getModel();
      if(_loc2_ != null)
      {
         _loc2_.removeEventListener(this.modelStateListener);
         _loc2_.removeEventListener(this.modelSelectionListener);
         this.modelStateListener = null;
         this.modelSelectionListener = null;
      }
      this.model = newModel;
      if(newModel != null)
      {
         this.modelStateListener = newModel.addChangeListener(this.__onModelStateChanged,this);
         this.modelSelectionListener = newModel.addSelectionListener(this.__onModelSelectionChanged,this);
      }
      if(newModel != _loc2_)
      {
         this.revalidate();
         this.repaint();
      }
   }
   function __onModelStateChanged()
   {
      this.fireStateChanged();
   }
   function __onModelSelectionChanged()
   {
      this.dispatchEvent(this.createEventObj(ON_SELECTION_CHANGED));
   }
   function getUI()
   {
      return org.aswing.plaf.ButtonUI(this.ui);
   }
   function setUI(ui)
   {
      super.setUI(ui);
   }
   function updateUI()
   {
   }
   function addActionListener(fuc, obj)
   {
      return this.addEventListener(org.aswing.EventDispatcher.ON_ACT,fuc,obj);
   }
   function addSelectionListener(func, obj)
   {
      return this.addEventListener(ON_SELECTION_CHANGED,func,obj);
   }
   function setAction(ac)
   {
      if(this.action != ac)
      {
         this.removeEventListener(this.action);
         this.action = ac;
         this.addEventListener(this.action);
      }
   }
   function getAction()
   {
      return this.action;
   }
   function setEnabled(b)
   {
      if(!b && this.model.isRollOver())
      {
         this.model.setRollOver(false);
      }
      super.setEnabled(b);
      this.model.setEnabled(b);
   }
   function isSelected()
   {
      return this.model.isSelected();
   }
   function setSelected(b)
   {
      this.model.setSelected(b);
   }
   function setRollOverEnabled(b)
   {
      if(this.rolloverEnabled != b)
      {
         this.rolloverEnabled = b;
         this.repaint();
      }
   }
   function isRollOverEnabled()
   {
      return this.rolloverEnabled;
   }
   function setMargin(m)
   {
      if(m instanceof org.aswing.plaf.UIResource)
      {
         this.defaultMargin = m;
      }
      if(m == null && this.defaultMargin != null)
      {
         m = this.defaultMargin;
      }
      var _loc3_ = this.margin;
      this.margin = m;
      if(_loc3_ == null || !m.equals(_loc3_))
      {
         this.revalidate();
      }
   }
   function getMargin()
   {
      var _loc2_ = this.margin;
      if(this.margin == null)
      {
         _loc2_ = this.defaultMargin;
      }
      if(_loc2_ == null || _loc2_ instanceof org.aswing.plaf.UIResource)
      {
         return new org.aswing.plaf.InsetsUIResource(_loc2_.top,_loc2_.left,_loc2_.bottom,_loc2_.right);
      }
      return new org.aswing.Insets(_loc2_.top,_loc2_.left,_loc2_.bottom,_loc2_.right);
   }
   function setContent(text, icon)
   {
      if(this.text != text)
      {
         this.text = text;
      }
      if(this.defaultIcon != icon)
      {
         this.uninstallIconWhenNextPaint(this.defaultIcon);
         this.defaultIcon = icon;
      }
      this.repaint();
      this.invalidate();
   }
   function setText(text)
   {
      if(this.text != text)
      {
         this.text = text;
         this.repaint();
         this.invalidate();
      }
   }
   function getText()
   {
      return this.text;
   }
   function setIcon(defaultIcon)
   {
      if(this.defaultIcon != defaultIcon)
      {
         this.uninstallIconWhenNextPaint(this.defaultIcon);
         this.defaultIcon = defaultIcon;
         this.repaint();
         this.invalidate();
      }
   }
   function getIcon()
   {
      return this.defaultIcon;
   }
   function getPressedIcon()
   {
      return this.pressedIcon;
   }
   function setPressedIcon(pressedIcon)
   {
      var _loc2_ = this.pressedIcon;
      this.pressedIcon = pressedIcon;
      if(pressedIcon != _loc2_)
      {
         this.uninstallIconWhenNextPaint(_loc2_);
         if(this.getModel().isPressed())
         {
            this.repaint();
         }
      }
   }
   function getSelectedIcon()
   {
      return this.selectedIcon;
   }
   function setSelectedIcon(selectedIcon)
   {
      var _loc2_ = this.selectedIcon;
      this.selectedIcon = selectedIcon;
      if(selectedIcon != _loc2_)
      {
         this.uninstallIconWhenNextPaint(_loc2_);
         if(this.isSelected())
         {
            this.repaint();
         }
      }
   }
   function getRollOverIcon()
   {
      return this.rolloverIcon;
   }
   function setRollOverIcon(rolloverIcon)
   {
      var _loc2_ = this.rolloverIcon;
      this.rolloverIcon = rolloverIcon;
      this.setRollOverEnabled(true);
      if(rolloverIcon != _loc2_)
      {
         this.uninstallIconWhenNextPaint(_loc2_);
         if(this.getModel().isRollOver())
         {
            this.repaint();
         }
      }
   }
   function getRollOverSelectedIcon()
   {
      return this.rolloverSelectedIcon;
   }
   function setRollOverSelectedIcon(rolloverSelectedIcon)
   {
      var _loc2_ = this.rolloverSelectedIcon;
      this.rolloverSelectedIcon = rolloverSelectedIcon;
      this.setRollOverEnabled(true);
      if(rolloverSelectedIcon != _loc2_)
      {
         this.uninstallIconWhenNextPaint(_loc2_);
         if(this.isSelected())
         {
            this.repaint();
         }
      }
   }
   function getDisabledIcon()
   {
      if(this.disabledIcon == null)
      {
         if(this.defaultIcon != null)
         {
            return new org.aswing.overflow.GrayFilteredIcon(this.defaultIcon);
         }
      }
      return this.disabledIcon;
   }
   function setDisabledIcon(disabledIcon)
   {
      var _loc2_ = this.disabledIcon;
      this.disabledIcon = disabledIcon;
      if(disabledIcon != _loc2_)
      {
         this.uninstallIconWhenNextPaint(_loc2_);
         if(!this.isEnabled())
         {
            this.repaint();
         }
      }
   }
   function getDisabledSelectedIcon()
   {
      if(this.disabledSelectedIcon == null)
      {
         if(this.selectedIcon == null)
         {
            return this.getDisabledIcon();
         }
         this.disabledSelectedIcon = new org.aswing.overflow.GrayFilteredIcon(this.selectedIcon);
      }
      return this.disabledSelectedIcon;
   }
   function setDisabledSelectedIcon(disabledSelectedIcon)
   {
      var _loc2_ = this.disabledSelectedIcon;
      this.disabledSelectedIcon = disabledSelectedIcon;
      if(disabledSelectedIcon != _loc2_)
      {
         this.uninstallIconWhenNextPaint(_loc2_);
         if(!this.isEnabled() && this.isSelected())
         {
            this.repaint();
            this.revalidate();
         }
      }
   }
   function getVerticalAlignment()
   {
      return this.verticalAlignment;
   }
   function setVerticalAlignment(alignment)
   {
      if(alignment == this.verticalAlignment)
      {
         return undefined;
      }
      this.verticalAlignment = alignment;
      this.repaint();
   }
   function getHorizontalAlignment()
   {
      return this.horizontalAlignment;
   }
   function setHorizontalAlignment(alignment)
   {
      if(alignment == this.horizontalAlignment)
      {
         return undefined;
      }
      this.horizontalAlignment = alignment;
      this.repaint();
   }
   function getVerticalTextPosition()
   {
      return this.verticalTextPosition;
   }
   function setVerticalTextPosition(textPosition)
   {
      if(textPosition == this.verticalTextPosition)
      {
         return undefined;
      }
      this.verticalTextPosition = textPosition;
      this.repaint();
      this.revalidate();
   }
   function getHorizontalTextPosition()
   {
      return this.horizontalTextPosition;
   }
   function setHorizontalTextPosition(textPosition)
   {
      if(textPosition == this.horizontalTextPosition)
      {
         return undefined;
      }
      this.horizontalTextPosition = textPosition;
      this.repaint();
      this.revalidate();
   }
   function getIconTextGap()
   {
      return this.iconTextGap;
   }
   function setIconTextGap(iconTextGap)
   {
      var _loc2_ = this.iconTextGap;
      this.iconTextGap = iconTextGap;
      if(iconTextGap != _loc2_)
      {
         this.revalidate();
         this.repaint();
      }
   }
   function __onPress()
   {
      this.getModel().setPressed(true);
      super.__onPress();
   }
   function __onRelease()
   {
      this.getModel().setReleased(true);
      super.__onRelease();
      this.fireActionEvent();
   }
   function __onReleaseOutside()
   {
      this.getModel().setRollOver(false);
      this.getModel().setReleased(true);
      super.__onReleaseOutside();
   }
   function __onRollOver()
   {
      this.getModel().setRollOver(true);
      super.__onRollOver();
   }
   function __onRollOut()
   {
      this.getModel().setRollOver(false);
      super.__onRollOut();
   }
}
