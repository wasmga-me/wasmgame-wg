class edu.colorado.phet.flashcommon.CommonDialog
{
   var common;
   var prefix;
   var tabHandler;
   var window;
   function CommonDialog(dialogPrefix, dialogTitle)
   {
      this.prefix = dialogPrefix;
      this.common = _level0.common;
      _level0[this.prefix + "Dialog"] = this;
      this.window = new org.aswing.JFrame(_level0,dialogTitle);
      this.window.setResizable(false);
      _level0[this.prefix + "Window"] = this.window;
      this.window.setBackground(this.common.backgroundColor);
      this.tabHandler = new edu.colorado.phet.flashcommon.TabHandler(false);
      this.window.addEventListener(org.aswing.overflow.JPopup.ON_WINDOW_CLOSING,org.aswing.util.Delegate.create(this,this.closeClicked));
      this.window.addEventListener(org.aswing.Component.ON_FOCUS_GAINED,org.aswing.util.Delegate.create(this,this.windowClicked));
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function displayMe()
   {
      this.window.setSize(this.window.getPreferredSize());
      this.window.setLocation((Stage.width - this.window.getWidth()) / 2,(Stage.height - this.window.getHeight()) / 2);
      this.window.show();
      this.setupTabHandler();
      this.common.keyboardHandler.addTabHandler(this.tabHandler);
      this.common.keyboardHandler.setTabHandler(this.tabHandler);
   }
   function setupTabHandler()
   {
      throw new Error("This should be overridden");
   }
   function manualClose()
   {
      this.window.hide();
      this.onClose();
   }
   function manualOpen()
   {
      this.tabHandler.reset();
      this.window.show();
      this.onOpen();
   }
   function closeClicked(src)
   {
      this.onClose();
   }
   function windowClicked(src)
   {
      this.debug("Focus changed!!!");
      this.tabHandler.giveMeFocus();
   }
   function onClose()
   {
      _level0.keyboardHandler.removeTabHandler(this.tabHandler);
   }
   function onOpen()
   {
      _level0.keyboardHandler.addTabHandler(this.tabHandler);
      _level0.keyboardHandler.setTabHandler(this.tabHandler);
   }
   static function openAboutDialog()
   {
      if(_level0.aboutWindow)
      {
         _level0.aboutDialog.manualOpen();
      }
      else
      {
         new edu.colorado.phet.flashcommon.AboutDialog();
      }
   }
   static function openAgreementDialog()
   {
      if(_level0.agreementWindow)
      {
         _level0.agreementDialog.manualOpen();
      }
      else
      {
         new edu.colorado.phet.flashcommon.AgreementDialog();
      }
   }
   static function openCreditsDialog()
   {
      if(_level0.creditsWindow)
      {
         _level0.creditsDialog.manualOpen();
      }
      else
      {
         new edu.colorado.phet.flashcommon.CreditsDialog();
      }
   }
   static function openMessageDialog(title, message, ok)
   {
      new edu.colorado.phet.flashcommon.MessageDialog(title,message,ok);
   }
   static function openPreferencesDialog()
   {
      if(_level0.preferencesWindow)
      {
         _level0.preferencesDialog.manualOpen();
      }
      else
      {
         new edu.colorado.phet.flashcommon.PreferencesDialog();
      }
   }
   static function openStatisticsDetailsDialog()
   {
      if(_level0.statisticsDetailsWindow)
      {
         _level0.statisticsDetailsDialog.manualOpen();
      }
      else
      {
         new edu.colorado.phet.flashcommon.StatisticsDetailsDialog();
      }
   }
   static function openUpdateInstallationDetailsDialog()
   {
      if(_level0.updateInstallationDetailsWindow)
      {
         _level0.updateInstallationDetailsDialog.manualOpen();
      }
      else
      {
         new edu.colorado.phet.flashcommon.UpdateInstallationDetailsDialog();
      }
   }
   static function openUpdateInstallationDialog(installerTimestamp, installerAskLaterDays)
   {
      if(_level0.updateInstallationWindow)
      {
         _level0.updateInstallationDialog.manualOpen();
      }
      else
      {
         new edu.colorado.phet.flashcommon.UpdateInstallationDialog(installerTimestamp,installerAskLaterDays);
      }
   }
   static function openUpdateSimDialog(versionMajor, versionMinor, versionDev, versionRevision, simAskLaterDays)
   {
      if(_level0.updateSimWindow)
      {
         _level0.updateSimDialog.manualOpen();
      }
      else
      {
         new edu.colorado.phet.flashcommon.UpdateSimDialog(versionMajor,versionMinor,versionDev,versionRevision,simAskLaterDays);
      }
   }
}
