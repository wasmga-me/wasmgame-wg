class org.aswing.plaf.basic.BasicMenuItemUI extends org.aswing.plaf.MenuItemUI
{
   var accelTextField;
   var acceleratorFont;
   var acceleratorForeground;
   var acceleratorSelectionForeground;
   var arrowIcon;
   var checkIcon;
   var defaultTextIconGap;
   var disabledForeground;
   var lastPaintedArrowIcon;
   var lastPaintedCheckIcon;
   var lastPaintedIcon;
   var menuItem;
   var menuItemLis;
   var selectionBackground;
   var selectionForeground;
   var textField;
   static var acceleratorRect;
   static var arrowIconRect;
   static var checkIconRect;
   static var iconRect;
   static var r;
   static var textRect;
   static var viewRect;
   static var zeroRect;
   static var MAX_TEXT_WIDTH = "maxTextWidth";
   static var MAX_ACC_WIDTH = "maxAccWidth";
   function BasicMenuItemUI()
   {
      super();
   }
   function installUI(c)
   {
      this.menuItem = org.aswing.overflow.JMenuItem(c);
      this.installDefaults();
      this.installListeners();
   }
   function uninstallUI(c)
   {
      this.menuItem = org.aswing.overflow.JMenuItem(c);
      this.uninstallDefaults();
      this.uninstallListeners();
      this.textField.removeTextField();
      this.accelTextField.removeTextField();
      this.textField = null;
      this.accelTextField = null;
   }
   function getPropertyPrefix()
   {
      return "MenuItem";
   }
   function installDefaults()
   {
      this.menuItem.setHorizontalAlignment(org.aswing.AbstractButton.LEFT);
      this.menuItem.setVerticalAlignment(org.aswing.AbstractButton.CENTER);
      var _loc2_ = this.getPropertyPrefix() + ".";
      org.aswing.LookAndFeel.installColorsAndFont(this.menuItem,_loc2_ + "background",_loc2_ + "foreground",_loc2_ + "font");
      org.aswing.LookAndFeel.installBorder(this.menuItem,_loc2_ + "border");
      org.aswing.LookAndFeel.installBasicProperties(this.menuItem,_loc2_);
      this.selectionBackground = org.aswing.UIManager.getColor(_loc2_ + "selectionBackground");
      this.selectionForeground = org.aswing.UIManager.getColor(_loc2_ + "selectionForeground");
      this.disabledForeground = org.aswing.UIManager.getColor(_loc2_ + "disabledForeground");
      this.acceleratorForeground = org.aswing.UIManager.getColor(_loc2_ + "acceleratorForeground");
      this.acceleratorSelectionForeground = org.aswing.UIManager.getColor(_loc2_ + "acceleratorSelectionForeground");
      this.acceleratorFont = org.aswing.UIManager.getFont(_loc2_ + "acceleratorFont");
      if(this.menuItem.getMargin() === undefined || this.menuItem.getMargin() instanceof org.aswing.plaf.UIResource)
      {
         this.menuItem.setMargin(org.aswing.UIManager.getInsets(_loc2_ + "margin"));
      }
      this.arrowIcon = org.aswing.UIManager.getIcon(_loc2_ + "arrowIcon");
      this.checkIcon = org.aswing.UIManager.getIcon(_loc2_ + "checkIcon");
      this.defaultTextIconGap = 4;
   }
   function installListeners()
   {
      this.menuItemLis = new Object();
      this.menuItemLis[org.aswing.overflow.JMenuItem.ON_ROLLOVER] = org.aswing.util.Delegate.create(this,this.____menuItemRollOver);
      this.menuItemLis[org.aswing.overflow.JMenuItem.ON_ROLLOUT] = org.aswing.util.Delegate.create(this,this.____menuItemRollOut);
      this.menuItemLis[org.aswing.overflow.JMenuItem.ON_RELEASEOUTSIDE] = this.menuItemLis[org.aswing.overflow.JMenuItem.ON_ROLLOUT];
      this.menuItemLis[org.aswing.overflow.JMenuItem.ON_ACT] = org.aswing.util.Delegate.create(this,this.____menuItemAct);
      this.menuItemLis[org.aswing.overflow.JMenuItem.ON_STATE_CHANGED] = org.aswing.util.Delegate.create(this,this.__menuStateChanged);
      this.menuItem.addEventListener(this.menuItemLis);
   }
   function uninstallDefaults()
   {
      org.aswing.LookAndFeel.uninstallBorder(this.menuItem);
   }
   function uninstallListeners()
   {
      this.menuItem.removeEventListener(this.menuItemLis);
      this.menuItemLis = null;
   }
   function processKeyEvent(code)
   {
      var _loc3_ = org.aswing.MenuSelectionManager.defaultManager();
      var _loc2_ = _loc3_.getSelectedPath();
      if(_loc2_[_loc2_.length - 1] != this.menuItem)
      {
         return undefined;
      }
      if(_loc3_.isEnterKey(code))
      {
         this.menuItem.click();
         return undefined;
      }
      if(_loc2_.length > 1 && _loc2_[_loc2_.length - 1] == this.menuItem)
      {
         if(_loc3_.isPageNavKey(code))
         {
            _loc2_.pop();
            _loc3_.setSelectedPath(_loc2_);
            org.aswing.MenuElement(_loc2_[_loc2_.length - 1]).processKeyEvent(code);
         }
         else if(_loc3_.isItemNavKey(code))
         {
            _loc2_.pop();
            if(_loc3_.isPrevItemKey(code))
            {
               _loc2_.push(_loc3_.prevSubElement(org.aswing.MenuElement(_loc2_[_loc2_.length - 1]),this.menuItem));
            }
            else
            {
               _loc2_.push(_loc3_.nextSubElement(org.aswing.MenuElement(_loc2_[_loc2_.length - 1]),this.menuItem));
            }
            _loc3_.setSelectedPath(_loc2_);
         }
      }
   }
   function __menuItemRollOver()
   {
      org.aswing.MenuSelectionManager.defaultManager().setSelectedPath(this.getPath());
      this.menuItem.repaint();
   }
   function __menuItemRollOut()
   {
      var _loc2_ = org.aswing.MenuSelectionManager.defaultManager().getSelectedPath();
      if(_loc2_.length > 1 && _loc2_[_loc2_.length - 1] == this.menuItem)
      {
         _loc2_.pop();
         org.aswing.MenuSelectionManager.defaultManager().setSelectedPath(_loc2_);
      }
      this.menuItem.repaint();
   }
   function __menuItemAct()
   {
      org.aswing.MenuSelectionManager.defaultManager().clearSelectedPath();
      this.menuItem.repaint();
   }
   function __menuStateChanged()
   {
      this.menuItem.repaint();
   }
   function ____menuItemRollOver()
   {
      this.__menuItemRollOver();
   }
   function ____menuItemRollOut()
   {
      this.__menuItemRollOut();
   }
   function ____menuItemAct()
   {
      this.__menuItemAct();
   }
   function isMenu()
   {
      return false;
   }
   function isTopMenu()
   {
      return false;
   }
   function shouldPaintSelected()
   {
      return this.menuItem.getModel().isRollOver();
   }
   function getPath()
   {
      var _loc7_ = org.aswing.MenuSelectionManager.defaultManager();
      var _loc3_ = _loc7_.getSelectedPath();
      var _loc5_;
      var _loc6_ = _loc3_.length;
      if(_loc6_ == 0)
      {
         return [];
      }
      var _loc4_ = this.menuItem.getParent();
      var _loc2_;
      if(org.aswing.MenuElement(_loc3_[_loc6_ - 1]).getMenuComponent() == _loc4_)
      {
         _loc5_ = _loc3_.concat();
         _loc5_.push(this.menuItem);
      }
      else
      {
         _loc2_ = _loc3_.length - 1;
         while(_loc2_ >= 0)
         {
            if(org.aswing.MenuElement(_loc3_[_loc2_]).getMenuComponent() == _loc4_)
            {
               break;
            }
            _loc2_ = _loc2_ - 1;
         }
         _loc5_ = _loc3_.slice(0,_loc2_ + 1);
         _loc5_.push(this.menuItem);
      }
      return _loc5_;
   }
   function create(c)
   {
      this.textField = c.createTextField("txt");
      this.accelTextField = c.createTextField("acctxt");
      c.setFontValidated(false);
   }
   function paint(c, g, b)
   {
      var _loc2_ = org.aswing.overflow.JMenuItem(c);
      this.paintMenuItem(_loc2_,g,b,this.checkIcon,this.arrowIcon,this.selectionBackground,this.selectionForeground,this.defaultTextIconGap);
   }
   function paintMenuItem(b, g, r, checkIcon, arrowIcon, background, foreground, defaultTextIconGap)
   {
      var _loc6_ = b.getModel();
      this.resetRects();
      viewRect.setRect(r);
      var _loc11_ = b.getFont();
      var _loc4_ = this.getAcceleratorText(b);
      var _loc7_ = this.layoutMenuItem(_loc11_,b.getText(),this.acceleratorFont,_loc4_,b.getIcon(),checkIcon,arrowIcon,b.getVerticalAlignment(),b.getHorizontalAlignment(),b.getVerticalTextPosition(),b.getHorizontalTextPosition(),viewRect,iconRect,textRect,acceleratorRect,checkIconRect,arrowIconRect,b.getText() != null ? defaultTextIconGap : 0,defaultTextIconGap);
      this.paintMenuBackground(b,g,r,background);
      var _loc12_ = this.shouldPaintSelected();
      this.paintCheckIcon(b,!this.useCheckAndArrow() ? null : checkIcon,g,checkIconRect.x,checkIconRect.y);
      var _loc3_ = null;
      if(b.getIcon() != null)
      {
         if(!_loc6_.isEnabled())
         {
            _loc3_ = b.getDisabledIcon();
         }
         else if(_loc6_.isPressed() && _loc6_.isRollOver())
         {
            _loc3_ = b.getPressedIcon();
            if(_loc3_ == null)
            {
               _loc3_ = b.getIcon();
            }
         }
         else
         {
            _loc3_ = b.getIcon();
         }
      }
      this.paintIcon(b,_loc3_,g,iconRect.x,iconRect.y);
      var _loc5_;
      if(_loc7_ != null && _loc7_ != "")
      {
         _loc5_ = b.getForeground();
         if(_loc12_)
         {
            _loc5_ = this.selectionForeground;
         }
         if(!b.isEnabled())
         {
            if(this.disabledForeground != null)
            {
               _loc5_ = this.disabledForeground;
            }
            else
            {
               _loc5_ = b.getBackground().brighter();
            }
         }
         this.textField._visible = true;
         this.paintTextField(b,textRect,this.textField,_loc7_,_loc11_,_loc5_,true);
      }
      else
      {
         this.textField._visible = false;
      }
      var _loc10_;
      var _loc14_;
      var _loc15_;
      var _loc9_;
      var _loc8_;
      if(_loc4_ != null && _loc4_ != "")
      {
         _loc10_ = 0;
         _loc14_ = this.menuItem.getParent();
         if(_loc14_ != null)
         {
            _loc15_ = _loc14_;
            _loc9_ = _loc15_.getClientProperty(MAX_ACC_WIDTH);
            if(_loc9_ == null)
            {
               _loc9_ = acceleratorRect.width;
            }
            _loc10_ = _loc9_ - acceleratorRect.width;
         }
         _loc8_ = new org.aswing.geom.Rectangle();
         _loc8_.x = acceleratorRect.x - _loc10_;
         _loc8_.y = acceleratorRect.y;
         _loc5_ = this.acceleratorForeground;
         if(!_loc6_.isEnabled())
         {
            if(this.disabledForeground != null)
            {
               _loc5_ = this.disabledForeground;
            }
            else
            {
               _loc5_ = b.getBackground().brighter();
            }
         }
         else if(_loc12_)
         {
            _loc5_ = this.acceleratorSelectionForeground;
         }
         this.accelTextField._visible = true;
         this.paintTextField(b,_loc8_,this.accelTextField,_loc4_,this.acceleratorFont,_loc5_,false);
      }
      else
      {
         this.accelTextField._visible = false;
      }
      this.paintArrowIcon(b,!this.useCheckAndArrow() ? null : arrowIcon,g,arrowIconRect.x,arrowIconRect.y);
   }
   function paintCheckIcon(b, icon, g, x, y)
   {
      if(this.lastPaintedCheckIcon != icon)
      {
         if(this.lastPaintedCheckIcon != null)
         {
            this.lastPaintedCheckIcon.uninstallIcon(b);
         }
         this.lastPaintedCheckIcon = icon;
      }
      icon.paintIcon(b,g,x,y);
   }
   function paintArrowIcon(b, icon, g, x, y)
   {
      if(this.lastPaintedArrowIcon != icon)
      {
         if(this.lastPaintedArrowIcon != null)
         {
            this.lastPaintedArrowIcon.uninstallIcon(b);
         }
         this.lastPaintedArrowIcon = icon;
      }
      icon.paintIcon(b,g,x,y);
   }
   function paintIcon(b, icon, g, x, y)
   {
      if(this.lastPaintedIcon != icon)
      {
         if(this.lastPaintedIcon != null)
         {
            this.lastPaintedIcon.uninstallIcon(b);
         }
         this.lastPaintedIcon = icon;
      }
      icon.paintIcon(b,g,x,y);
   }
   function paintMenuBackground(menuItem, g, r, bgColor)
   {
      var _loc5_ = menuItem.getModel();
      var _loc3_ = bgColor;
      if(menuItem.isOpaque())
      {
         if(!this.shouldPaintSelected())
         {
            _loc3_ = menuItem.getBackground();
         }
         g.fillRectangle(new org.aswing.graphics.SolidBrush(_loc3_),r.x,r.y,r.width,r.height);
      }
      else if(this.shouldPaintSelected())
      {
         g.fillRectangle(new org.aswing.graphics.SolidBrush(_loc3_),r.x,r.y,r.width,r.height);
      }
   }
   function paintTextField(b, tRect, textField, text, font, color, validateFont)
   {
      if(textField.text != text)
      {
         textField.text = text;
      }
      if(validateFont && !b.isFontValidated())
      {
         org.aswing.ASWingUtils.applyTextFont(textField,font);
         b.setFontValidated(true);
      }
      org.aswing.ASWingUtils.applyTextColor(textField,color);
      textField._x = tRect.x;
      textField._y = tRect.y;
   }
   function resetRects()
   {
      if(zeroRect == null)
      {
         zeroRect = new org.aswing.geom.Rectangle(0,0,0,0);
         iconRect = new org.aswing.geom.Rectangle();
         textRect = new org.aswing.geom.Rectangle();
         acceleratorRect = new org.aswing.geom.Rectangle();
         checkIconRect = new org.aswing.geom.Rectangle();
         arrowIconRect = new org.aswing.geom.Rectangle();
         viewRect = new org.aswing.geom.Rectangle(0,0,1.7976931348623157e+308,1.7976931348623157e+308);
         r = new org.aswing.geom.Rectangle();
      }
      iconRect.setRect(zeroRect);
      textRect.setRect(zeroRect);
      acceleratorRect.setRect(zeroRect);
      checkIconRect.setRect(zeroRect);
      arrowIconRect.setRect(zeroRect);
      viewRect.setRect(0,0,100000,100000);
      r.setRect(zeroRect);
   }
   function getPreferredMenuItemSize(b, checkIcon, arrowIcon, defaultTextIconGap)
   {
      var _loc14_ = b.getIcon();
      var _loc7_ = b.getText();
      var _loc12_ = this.getAcceleratorText(b);
      var _loc13_ = b.getFont();
      this.resetRects();
      this.layoutMenuItem(_loc13_,_loc7_,this.acceleratorFont,_loc12_,_loc14_,checkIcon,arrowIcon,b.getVerticalAlignment(),b.getHorizontalAlignment(),b.getVerticalTextPosition(),b.getHorizontalTextPosition(),viewRect,iconRect,textRect,acceleratorRect,checkIconRect,arrowIconRect,_loc7_ != null ? defaultTextIconGap : 0,defaultTextIconGap);
      r = textRect.union(iconRect);
      var _loc11_ = this.menuItem.getParent();
      var _loc4_;
      var _loc10_;
      var _loc8_;
      var _loc9_;
      var _loc6_;
      if(_loc11_ != null && !this.isTopMenu())
      {
         _loc4_ = _loc11_;
         _loc10_ = _loc4_.getClientProperty(MAX_TEXT_WIDTH);
         _loc8_ = _loc4_.getClientProperty(MAX_ACC_WIDTH);
         _loc9_ = _loc10_ == null ? 0 : _loc10_;
         _loc6_ = _loc8_ == null ? 0 : _loc8_;
         if(r.width < _loc9_)
         {
            r.width = _loc9_;
         }
         else
         {
            _loc4_.putClientProperty(MAX_TEXT_WIDTH,r.width);
         }
         if(acceleratorRect.width > _loc6_)
         {
            _loc6_ = acceleratorRect.width;
            _loc4_.putClientProperty(MAX_ACC_WIDTH,acceleratorRect.width);
         }
         r.width += _loc6_;
         r.width += defaultTextIconGap;
      }
      if(this.useCheckAndArrow())
      {
         r.width += checkIconRect.width;
         r.width += defaultTextIconGap;
         r.width += defaultTextIconGap;
         r.width += arrowIconRect.width;
      }
      r.width += 2 * defaultTextIconGap;
      var _loc3_ = b.getInsets();
      if(_loc3_ != null)
      {
         r.width += _loc3_.left + _loc3_.right;
         r.height += _loc3_.top + _loc3_.bottom;
      }
      r.width = Math.ceil(r.width);
      r.height = Math.ceil(r.height);
      if(r.width % 2 == 0)
      {
         r.width++;
      }
      if(r.height % 2 == 0)
      {
         r.height++;
      }
      return r.getSize();
   }
   function getAcceleratorText(b)
   {
      if(b.getAccelerator() == null)
      {
         return "";
      }
      return b.getAccelerator().getDescription();
   }
   function layoutMenuItem(font, text, accelFont, acceleratorText, icon, checkIcon, arrowIcon, verticalAlignment, horizontalAlignment, verticalTextPosition, horizontalTextPosition, viewRect, iconRect, textRect, acceleratorRect, checkIconRect, arrowIconRect, textIconGap, menuItemGap)
   {
      org.aswing.ASWingUtils.layoutCompoundLabel(font,text,icon,verticalAlignment,horizontalAlignment,verticalTextPosition,horizontalTextPosition,viewRect,iconRect,textRect,textIconGap);
      var _loc9_;
      if(acceleratorText == null || acceleratorText == "")
      {
         acceleratorRect.width = acceleratorRect.height = 0;
         acceleratorText = "";
      }
      else
      {
         _loc9_ = accelFont.getASTextFormat().getTextExtent(acceleratorText);
         acceleratorRect.width = Math.ceil(_loc9_.getTextFieldWidth());
         acceleratorRect.height = Math.ceil(_loc9_.getTextFieldHeight());
      }
      if(this.useCheckAndArrow())
      {
         if(checkIcon != null)
         {
            checkIconRect.width = Math.ceil(checkIcon.getIconWidth());
            checkIconRect.height = Math.ceil(checkIcon.getIconHeight());
         }
         else
         {
            checkIconRect.width = checkIconRect.height = 0;
         }
         if(arrowIcon != null)
         {
            arrowIconRect.width = Math.ceil(arrowIcon.getIconWidth());
            arrowIconRect.height = Math.ceil(arrowIcon.getIconHeight());
         }
         else
         {
            arrowIconRect.width = arrowIconRect.height = 0;
         }
      }
      var _loc4_ = iconRect.union(textRect);
      textRect.x += menuItemGap;
      iconRect.x += menuItemGap;
      acceleratorRect.x = viewRect.x + viewRect.width - arrowIconRect.width - menuItemGap * 2 - acceleratorRect.width;
      if(this.useCheckAndArrow())
      {
         checkIconRect.x = viewRect.x + menuItemGap;
         textRect.x += menuItemGap + checkIconRect.width;
         iconRect.x += menuItemGap + checkIconRect.width;
         arrowIconRect.x = viewRect.x + viewRect.width - menuItemGap - arrowIconRect.width;
      }
      acceleratorRect.y = _loc4_.y + Math.floor(_loc4_.height / 2) - Math.floor(acceleratorRect.height / 2);
      if(this.useCheckAndArrow())
      {
         arrowIconRect.y = _loc4_.y + Math.floor(_loc4_.height / 2) - Math.floor(arrowIconRect.height / 2);
         checkIconRect.y = _loc4_.y + Math.floor(_loc4_.height / 2) - Math.floor(checkIconRect.height / 2);
      }
      return text;
   }
   function useCheckAndArrow()
   {
      return !this.isTopMenu();
   }
   function getPreferredSize(c)
   {
      var _loc2_ = org.aswing.overflow.JMenuItem(c);
      return this.getPreferredMenuItemSize(_loc2_,this.checkIcon,this.arrowIcon,this.defaultTextIconGap);
   }
   function getMinimumSize(c)
   {
      var _loc2_ = this.menuItem.getInsets().getOutsideSize();
      if(this.menuItem.getMargin() != null)
      {
         _loc2_ = this.menuItem.getMargin().getOutsideSize(_loc2_);
      }
      return _loc2_;
   }
   function getMaximumSize(c)
   {
      return new org.aswing.geom.Dimension(1.7976931348623157e+308,1.7976931348623157e+308);
   }
}
