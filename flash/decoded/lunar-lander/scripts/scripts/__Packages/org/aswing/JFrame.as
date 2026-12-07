class org.aswing.JFrame extends org.aswing.JWindow
{
   var closable;
   var createEventObj;
   var defaultCloseOperation;
   var dispatchEvent;
   var dispose;
   var dragDirectly;
   var dragable;
   var fireStateChanged;
   var getLayout;
   var hide;
   var icon;
   var maximizedBounds;
   var repaint;
   var resizable;
   var resizer;
   var revalidate;
   var root_mc;
   var setName;
   var setUI;
   var state;
   var title;
   var updateUINow;
   static var ON_STATE_CHANGED = "onStateChanged";
   static var ON_ABILITY_CHANGED = "onAbilityChanged";
   static var NORMAL = 0;
   static var ICONIFIED = 2;
   static var MAXIMIZED_HORIZ = 4;
   static var MAXIMIZED_VERT = 8;
   static var MAXIMIZED = 12;
   static var DO_NOTHING_ON_CLOSE = 0;
   static var HIDE_ON_CLOSE = 1;
   static var DISPOSE_ON_CLOSE = 2;
   function JFrame(owner, title, modal)
   {
      super(!org.aswing.util.StringUtils.isString(title) ? (!org.aswing.util.StringUtils.isString(owner) ? owner : undefined) : owner,!org.aswing.util.StringUtils.isString(title) ? title : modal);
      if(org.aswing.util.StringUtils.isString(title))
      {
         this.title = org.aswing.util.StringUtils.castString(title);
      }
      else if(org.aswing.util.StringUtils.isString(owner))
      {
         this.title = org.aswing.util.StringUtils.castString(owner);
      }
      this.state = NORMAL;
      this.defaultCloseOperation = HIDE_ON_CLOSE;
      this.dragable = true;
      this.resizable = true;
      this.closable = true;
      this.setName("JFrame");
      this.updateUINow = true;
      this.updateUI();
   }
   function updateUI()
   {
      if(this.updateUINow)
      {
         this.setUI(org.aswing.plaf.WindowUI(org.aswing.UIManager.getUI(this)));
      }
   }
   function getUIClassID()
   {
      return "FrameUI";
   }
   function getDefaultBasicUIClass()
   {
      return org.aswing.plaf.asw.ASWingFrameUI;
   }
   function setTitle(t)
   {
      if(this.title != t)
      {
         this.title = t;
         this.repaint();
         this.revalidate();
         org.aswing.WindowLayout(this.getLayout()).getTitleBar().repaint();
      }
   }
   function getTitle()
   {
      return this.title;
   }
   function setIcon(ico)
   {
      if(this.icon != ico)
      {
         this.icon = ico;
         this.repaint();
         this.revalidate();
      }
   }
   function getIcon()
   {
      return this.icon;
   }
   function setResizable(b)
   {
      if(this.resizable != b)
      {
         this.resizable = b;
         this.getResizer().setEnabled(b);
         this.repaint();
         this.revalidate();
      }
   }
   function isResizable()
   {
      return this.resizable;
   }
   function setDragable(b)
   {
      if(this.dragable != b)
      {
         this.dragable = b;
         this.repaint();
         this.revalidate();
      }
   }
   function isDragable()
   {
      return this.dragable;
   }
   function setClosable(b)
   {
      if(this.closable != b)
      {
         this.closable = b;
         this.repaint();
         this.revalidate();
      }
   }
   function isClosable()
   {
      return this.closable;
   }
   function pack()
   {
      if(this.getState() == NORMAL)
      {
         super.pack();
      }
   }
   function getMaximizedBounds()
   {
      if(this.maximizedBounds == null)
      {
         return org.aswing.ASWingUtils.getVisibleMaximizedBounds(this.root_mc._parent);
      }
      return new org.aswing.geom.Rectangle(this.maximizedBounds);
   }
   function setMaximizedBounds(b)
   {
      if(b != null)
      {
         this.maximizedBounds = new org.aswing.geom.Rectangle(b);
         this.revalidate();
      }
      else
      {
         this.maximizedBounds = null;
      }
   }
   function setDefaultCloseOperation(operation)
   {
      if(operation != DO_NOTHING_ON_CLOSE && operation != HIDE_ON_CLOSE && operation != DISPOSE_ON_CLOSE)
      {
         operation = HIDE_ON_CLOSE;
      }
      this.defaultCloseOperation = operation;
   }
   function getDefaultCloseOperation()
   {
      return this.defaultCloseOperation;
   }
   function setState(s)
   {
      if(this.state != s)
      {
         this.state = s;
         this.fireStateChanged();
         if(this.state == ICONIFIED)
         {
            this.dispatchEvent(org.aswing.JWindow.ON_WINDOW_ICONIFIED,this.createEventObj(org.aswing.JWindow.ON_WINDOW_ICONIFIED));
         }
         else if(this.state & MAXIMIZED_HORIZ == MAXIMIZED_HORIZ || this.state & MAXIMIZED_VERT == MAXIMIZED_VERT)
         {
            this.dispatchEvent(org.aswing.JWindow.ON_WINDOW_MAXIMIZED,this.createEventObj(org.aswing.JWindow.ON_WINDOW_MAXIMIZED));
         }
         else
         {
            this.dispatchEvent(org.aswing.JWindow.ON_WINDOW_RESTORED,this.createEventObj(org.aswing.JWindow.ON_WINDOW_RESTORED));
         }
         return undefined;
      }
   }
   function getState()
   {
      return this.state;
   }
   function setResizer(r)
   {
      if(r != this.resizer && r != null)
      {
         this.resizer = r;
         org.aswing.resizer.ResizerController.init(this,r);
         r.setEnabled(this.isResizable());
      }
   }
   function getResizer()
   {
      return this.resizer;
   }
   function setResizeDirectly(b)
   {
      this.resizer.setResizeDirectly(b);
   }
   function isResizeDirectly()
   {
      return this.resizer.isResizeDirectly();
   }
   function setDragDirectly(b)
   {
      this.dragDirectly = b;
   }
   function isDragDirectly()
   {
      return this.dragDirectly;
   }
   function closeReleased()
   {
      this.dispatchEvent(org.aswing.overflow.JPopup.ON_WINDOW_CLOSING,this.createEventObj(org.aswing.overflow.JPopup.ON_WINDOW_CLOSING));
      this.tryToClose();
   }
   function tryToClose()
   {
      if(this.defaultCloseOperation == HIDE_ON_CLOSE)
      {
         this.hide();
      }
      else if(this.defaultCloseOperation == DISPOSE_ON_CLOSE)
      {
         this.dispose();
      }
   }
}
