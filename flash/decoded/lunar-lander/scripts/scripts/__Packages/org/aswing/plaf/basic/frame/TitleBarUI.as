class org.aswing.plaf.basic.frame.TitleBarUI extends org.aswing.plaf.ComponentUI
{
   var activeBorderColor;
   var activeColor;
   var activeListener;
   var activeTextColor;
   var closeButton;
   var closeIcon;
   var defaultIcon;
   var frame;
   var iconifiedButton;
   var iconifiedIcon;
   var inactiveBorderColor;
   var inactiveColor;
   var inactiveTextColor;
   var lastNormalStateBounds;
   var locationChangedListener;
   var maximizeIcon;
   var normalIcon;
   var resizeButton;
   var sizeChangedListener;
   var stageChangedListener;
   var stateChangeLocation;
   var stateChangeSize;
   var stateChangedListener;
   var titleBar;
   var titleTextField;
   var unactiveListener;
   static var iconRect;
   static var textRect;
   static var viewRect;
   static var ICON_TEXT_GAP = 2;
   function TitleBarUI()
   {
      super();
      this.stateChangeSize = false;
      this.stateChangeLocation = false;
      this.lastNormalStateBounds = new org.aswing.geom.Rectangle();
      checkRectsForCountLayout();
   }
   function installUI(c)
   {
      this.titleBar = org.aswing.plaf.basic.frame.FrameTitleBar(c);
      this.titleBar.setFocusable(false);
      this.frame = this.titleBar.getFrame();
      this.installDefaults();
      this.installComponents();
      this.installListeners();
   }
   function installDefaults()
   {
      this.titleBar.setLayout(org.aswing.plaf.basic.frame.TitleBarLayout.createInstance());
      this.defaultIcon = org.aswing.UIManager.getIcon("Frame.icon");
      this.activeColor = org.aswing.UIManager.getColor("Frame.activeCaption");
      this.activeTextColor = org.aswing.UIManager.getColor("Frame.activeCaptionText");
      this.inactiveColor = org.aswing.UIManager.getColor("Frame.inactiveCaption");
      this.inactiveTextColor = org.aswing.UIManager.getColor("Frame.inactiveCaptionText");
      this.activeBorderColor = org.aswing.UIManager.getColor("Frame.activeCaptionBorder");
      this.inactiveBorderColor = org.aswing.UIManager.getColor("Frame.inactiveCaptionBorder");
      this.iconifiedIcon = org.aswing.UIManager.getIcon("Frame.iconifiedIcon");
      this.normalIcon = org.aswing.UIManager.getIcon("Frame.normalIcon");
      this.maximizeIcon = org.aswing.UIManager.getIcon("Frame.maximizeIcon");
      this.closeIcon = org.aswing.UIManager.getIcon("Frame.closeIcon");
      this.titleBar.setBackground(this.activeColor);
      this.titleBar.setForeground(this.activeTextColor);
      this.titleBar.setOpaque(true);
   }
   function installComponents()
   {
      this.iconifiedButton = new org.aswing.JButton(null,this.iconifiedIcon);
      this.resizeButton = new org.aswing.JButton(null,this.maximizeIcon);
      this.closeButton = new org.aswing.JButton(null,this.closeIcon);
      this.titleBar.append(this.iconifiedButton);
      this.titleBar.append(this.resizeButton);
      this.titleBar.append(this.closeButton);
      this.iconifiedButton.addActionListener(this.__iconifiedPressed,this);
      this.resizeButton.addActionListener(this.__resizePressed,this);
      this.closeButton.addActionListener(this.__closePressed,this);
   }
   function installListeners()
   {
      this.stateChangedListener = this.frame.addEventListener(org.aswing.JFrame.ON_STATE_CHANGED,this.__stateChanged,this);
      this.sizeChangedListener = this.frame.addEventListener(org.aswing.Component.ON_RESIZED,this.__sizeChanged,this);
      this.locationChangedListener = this.frame.addEventListener(org.aswing.Component.ON_MOVED,this.__frameMoved,this);
      this.stageChangedListener = new Object();
      this.stageChangedListener.onResize = org.aswing.util.Delegate.create(this,this.__stageChanged);
      this.activeListener = this.frame.addEventListener(org.aswing.JWindow.ON_WINDOW_ACTIVATED,this.__frameActived,this);
      this.unactiveListener = this.frame.addEventListener(org.aswing.JWindow.ON_WINDOW_DEACTIVATED,this.__frameUnactived,this);
   }
   function uninstallUI(c)
   {
      this.uninstallDefaults();
      this.uninstallComponents();
      this.uninstallListeners();
      this.titleTextField.removeTextField();
   }
   function uninstallDefaults()
   {
   }
   function uninstallComponents()
   {
      this.titleBar.remove(this.iconifiedButton);
      this.titleBar.remove(this.resizeButton);
      this.titleBar.remove(this.closeButton);
   }
   function uninstallListeners()
   {
      this.frame.removeEventListener(this.stateChangedListener);
      this.frame.removeEventListener(this.sizeChangedListener);
      this.frame.removeEventListener(this.locationChangedListener);
      Stage.removeListener(this.stageChangedListener);
      this.frame.removeEventListener(this.activeListener);
      this.frame.removeEventListener(this.unactiveListener);
   }
   function create(c)
   {
      this.titleTextField = c.createTextField("titleText");
      this.adjustButtons();
      this.adjustResizerEnable();
      if(this.frame.getState() == org.aswing.JFrame.NORMAL)
      {
         this.lastNormalStateBounds.setRect(this.frame.getBounds());
      }
   }
   function __frameActived()
   {
      this.titleBar.repaint();
   }
   function __frameUnactived()
   {
      this.titleBar.repaint();
   }
   function __stageChanged()
   {
      if(Stage.scaleMode != "noScale")
      {
         return undefined;
      }
      if(this.isMaximized())
      {
         this.setSizeToFixMaxmimized();
         this.frame.revalidateIfNecessary();
      }
   }
   function __iconifiedPressed()
   {
      this.frame.setState(org.aswing.JFrame.ICONIFIED);
   }
   function __resizePressed()
   {
      if(this.isNormalIcon())
      {
         this.frame.setState(org.aswing.JFrame.NORMAL);
      }
      else
      {
         this.frame.setState(org.aswing.JFrame.MAXIMIZED);
      }
   }
   function __closePressed()
   {
      this.frame.closeReleased();
   }
   function __frameMoved()
   {
      if(this.stateChangeLocation)
      {
         this.stateChangeLocation = false;
      }
      else
      {
         this.lastNormalStateBounds.setLocation(this.frame.getLocation());
      }
   }
   function __sizeChanged()
   {
      if(this.stateChangeSize || this.frame.getState() == org.aswing.JFrame.ICONIFIED)
      {
         this.stateChangeSize = false;
      }
      else
      {
         this.lastNormalStateBounds.setSize(this.frame.getSize());
      }
   }
   function __stateChanged()
   {
      var _loc2_ = this.frame.getState();
      if(_loc2_ != org.aswing.JFrame.ICONIFIED && _loc2_ != org.aswing.JFrame.NORMAL && _loc2_ != org.aswing.JFrame.MAXIMIZED_HORIZ && _loc2_ != org.aswing.JFrame.MAXIMIZED_VERT && _loc2_ != org.aswing.JFrame.MAXIMIZED)
      {
         _loc2_ = org.aswing.JFrame.NORMAL;
      }
      var _loc3_;
      if(_loc2_ == org.aswing.JFrame.ICONIFIED)
      {
         this.iconifiedButton.setVisible(false);
         this.switchResizeIcon();
         _loc3_ = this.titleBar.getMinimumSize();
         this.stateChangeSize = true;
         this.frame.setSize(this.frame.getInsets().getOutsideSize(_loc3_));
         this.stateChangeSize = false;
         Stage.removeListener(this.stageChangedListener);
      }
      else if(_loc2_ == org.aswing.JFrame.NORMAL)
      {
         this.stateChangeSize = true;
         this.frame.setBounds(this.lastNormalStateBounds);
         this.stateChangeSize = false;
         if(this.isNeedToViewIconifiedButton())
         {
            this.iconifiedButton.setVisible(true);
         }
         this.switchToMaximizButton();
         Stage.removeListener(this.stageChangedListener);
      }
      else
      {
         this.setSizeToFixMaxmimized();
      }
      this.frame.revalidateIfNecessary();
   }
   function setSizeToFixMaxmimized()
   {
      var _loc4_ = this.frame.getState();
      var _loc3_ = this.frame.getMaximizedBounds();
      var _loc2_ = this.frame.getBounds();
      if((_loc4_ & org.aswing.JFrame.MAXIMIZED_HORIZ) == org.aswing.JFrame.MAXIMIZED_HORIZ)
      {
         _loc2_.x = _loc3_.x;
         _loc2_.width = _loc3_.width;
      }
      if((_loc4_ & org.aswing.JFrame.MAXIMIZED_VERT) == org.aswing.JFrame.MAXIMIZED_VERT)
      {
         _loc2_.y = _loc3_.y;
         _loc2_.height = _loc3_.height;
      }
      this.stateChangeSize = true;
      this.stateChangeLocation = true;
      this.frame.setBounds(_loc2_);
      this.stateChangeSize = false;
      this.stateChangeLocation = false;
      if(this.isNeedToViewIconifiedButton())
      {
         this.iconifiedButton.setVisible(true);
      }
      this.switchToNormalButton();
      Stage.addListener(this.stageChangedListener);
   }
   function isNormalIcon()
   {
      return this.resizeButton.getIcon() == this.normalIcon;
   }
   function switchResizeIcon()
   {
      if(this.isNormalIcon())
      {
         this.switchToMaximizButton();
      }
      else
      {
         this.switchToNormalButton();
      }
   }
   function switchToMaximizButton()
   {
      this.resizeButton.setIcon(this.maximizeIcon);
   }
   function switchToNormalButton()
   {
      this.resizeButton.setIcon(this.normalIcon);
   }
   static function checkRectsForCountLayout()
   {
      if(viewRect == null)
      {
         viewRect = new org.aswing.geom.Rectangle();
         textRect = new org.aswing.geom.Rectangle();
         iconRect = new org.aswing.geom.Rectangle();
      }
   }
   function paint(c, g, r)
   {
      super.paint(c,g,r);
      var _loc3_ = this.frame.getIcon();
      if(_loc3_ == null)
      {
         _loc3_ = this.defaultIcon;
      }
      _loc3_.uninstallIcon(c);
      viewRect.setRect(r);
      var _loc8_ = org.aswing.plaf.basic.frame.TitleBarLayout(this.titleBar.getLayout());
      var _loc5_ = 0;
      var _loc4_ = 0;
      if(this.iconifiedButton.isVisible())
      {
         _loc4_ = _loc4_ + 1;
         _loc5_ += this.iconifiedButton.getWidth();
      }
      if(this.resizeButton.isVisible())
      {
         _loc4_ = _loc4_ + 1;
         _loc5_ += this.resizeButton.getWidth();
      }
      if(this.closeButton.isVisible())
      {
         _loc4_ = _loc4_ + 1;
         _loc5_ += this.closeButton.getWidth();
      }
      viewRect.width -= _loc5_ + Math.max(0,_loc4_ - 1) * _loc8_.getHorizontalGap();
      textRect.x = textRect.y = textRect.width = textRect.height = 0;
      iconRect.x = iconRect.y = iconRect.width = iconRect.height = 0;
      var _loc6_ = org.aswing.ASWingUtils.layoutCompoundLabel(c.getFont(),this.frame.getTitle(),_loc3_,org.aswing.ASWingConstants.CENTER,org.aswing.ASWingConstants.LEFT,org.aswing.ASWingConstants.CENTER,org.aswing.ASWingConstants.RIGHT,viewRect,iconRect,textRect,this.frame.getTitle() != null ? ICON_TEXT_GAP : 0);
      if(_loc3_ != null)
      {
         _loc3_.paintIcon(c,g,iconRect.x,iconRect.y);
      }
      if(_loc6_ != null && _loc6_ != "")
      {
         this.titleTextField.text = _loc6_;
         org.aswing.ASWingUtils.applyTextFontAndColor(this.titleTextField,this.frame.getFont(),!this.frame.isActive() ? this.inactiveTextColor : this.activeTextColor);
         this.titleTextField._x = textRect.x;
         this.titleTextField._y = textRect.y;
      }
      this.adjustButtons();
      this.adjustResizerEnable();
   }
   function isMaximized()
   {
      var _loc2_ = this.frame.getState();
      return (_loc2_ & org.aswing.JFrame.MAXIMIZED_HORIZ) == org.aswing.JFrame.MAXIMIZED_HORIZ || (_loc2_ & org.aswing.JFrame.MAXIMIZED_VERT) == org.aswing.JFrame.MAXIMIZED_VERT;
   }
   function isNeedToViewIconifiedButton()
   {
      return this.frame.isResizable() && this.frame.getState() != org.aswing.JFrame.ICONIFIED;
   }
   function isNeedToViewResizeButton()
   {
      return this.frame.isResizable();
   }
   function isNeedToViewCloseButton()
   {
      return this.frame.isClosable();
   }
   function adjustButtons()
   {
      this.iconifiedButton.setVisible(this.isNeedToViewIconifiedButton());
      this.resizeButton.setVisible(this.isNeedToViewResizeButton());
      this.closeButton.setVisible(this.isNeedToViewCloseButton());
   }
   function adjustResizerEnable()
   {
      this.frame.getResizer().setEnabled(this.frame.isResizable() && this.frame.getState() == org.aswing.JFrame.NORMAL);
   }
}
