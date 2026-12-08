class edu.colorado.phet.flashcommon.Preferences
{
   var FIELD_ASK_LATER;
   var FIELD_SKIPPED_REVISION;
   var FIELD_VISITS_EVER;
   var FIELD_VISITS_SINCE;
   var common;
   var sharedObject;
   static var CURRENT_PREF_VERSION = 1.35;
   static var FIELD_INSTALLATION_ASK_LATER = "installationAskLater";
   function Preferences()
   {
      this.common = _level0.common;
      _level0.preferences = this;
      this.common.preferences = this;
      this.load();
      this.FIELD_SKIPPED_REVISION = this.common.getSimName() + "_skippedRevision";
      this.FIELD_ASK_LATER = this.common.getSimName() + "_askLater";
      this.FIELD_VISITS_SINCE = this.common.getSimName() + "_visitsSince";
      this.FIELD_VISITS_EVER = this.common.getSimName() + "_visitsEver";
      if(this.sharedObject.data.exists && (!this.sharedObject.data.dataVersion || this.sharedObject.data.dataVersion != CURRENT_PREF_VERSION))
      {
         this.debug("Preferences: DEVELOPMENT: resetting shared object, new information to be stored\n");
         this.reset();
      }
      Key.addListener(this);
      if(!this.sharedObject.data.exists)
      {
         this.debug("Preferences do not exist! Creating, and filling with defaults.\n");
         this.sharedObject.data.exists = true;
         this.sharedObject.data.allowStatistics = true;
         this.sharedObject.data.checkForUpdates = true;
         this.sharedObject.data.dataVersion = CURRENT_PREF_VERSION;
         this.sharedObject.data[FIELD_INSTALLATION_ASK_LATER] = 0;
         this.sharedObject.data.userPreferencesFileCreationTime = new Date().valueOf();
         this.sharedObject.data.userTotalSessions = 0;
         this.sharedObject.data.latestPrivacyAgreementVersion = 0;
      }
      else
      {
         this.debug("Found preferences\n");
      }
      if(this.userAllowsStatistics())
      {
         this.incrementVisit();
      }
      this.initUpdateInfo();
      this.save();
      for(var _loc2_ in this.sharedObject.data)
      {
         this.debug("    pref: " + _loc2_ + " = " + String(this.sharedObject.data[_loc2_]) + "\n");
      }
      if(!this.isPrivacyOK() && !this.common.fromPhetWebsite())
      {
         _level0.privacyDialog = new edu.colorado.phet.flashcommon.PrivacyDialog();
      }
      else
      {
         this.common.postAgreement();
      }
      this.unload();
   }
   function debug(str)
   {
      _level0.debug(str);
   }
   function load()
   {
      this.sharedObject = SharedObject.getLocal("phetPrefs","/");
   }
   function unload()
   {
      delete this.sharedObject;
   }
   function isPrivacyOK()
   {
      return this.common.getAgreementVersion() <= this.sharedObject.data.latestPrivacyAgreementVersion;
   }
   function agreeToPrivacy()
   {
      this.load();
      this.sharedObject.data.latestPrivacyAgreementVersion = this.common.getAgreementVersion();
      this.save();
      this.unload();
   }
   function userAllowsStatistics()
   {
      return this.sharedObject.data.allowStatistics;
   }
   function areStatisticsMessagesAllowed()
   {
      if(this.common.fromPhetWebsite())
      {
         this.debug("From PhET website: no statistics allowed\n");
         return false;
      }
      return this.userAllowsStatistics();
   }
   function userAllowsUpdates()
   {
      return this.sharedObject.data.checkForUpdates;
   }
   function areUpdatesAllowed()
   {
      if(this.common.fromPhetWebsite())
      {
         this.debug("From PhET website: no updates allowed (or needed)\n");
         return false;
      }
      this.load();
      var _loc2_ = this.userAllowsUpdates();
      this.unload();
      return _loc2_;
   }
   function getSkippedRevision()
   {
      this.load();
      var _loc2_ = this.sharedObject.data[this.FIELD_SKIPPED_REVISION];
      this.unload();
      return _loc2_;
   }
   function setSkippedRevision(revision)
   {
      this.load();
      this.sharedObject.data[this.FIELD_SKIPPED_REVISION] = revision;
      this.save();
      this.unload();
   }
   function setSimAskLater(days)
   {
      this.load();
      var _loc2_ = new Date().valueOf() + days * 24 * 60 * 60 * 1000;
      this.sharedObject.data[this.FIELD_ASK_LATER] = _loc2_;
      this.debug("Preferences: sim ask later set to " + edu.colorado.phet.flashcommon.FlashCommon.dateString(edu.colorado.phet.flashcommon.FlashCommon.dateOfMilliseconds(_loc2_)) + "\n");
      this.save();
      this.unload();
   }
   function setInstallationAskLater(days)
   {
      this.load();
      var _loc2_ = new Date().valueOf() + days * 24 * 60 * 60 * 1000;
      this.sharedObject.data[FIELD_INSTALLATION_ASK_LATER] = _loc2_;
      this.debug("Preferences: installation ask later set to " + edu.colorado.phet.flashcommon.FlashCommon.dateString(edu.colorado.phet.flashcommon.FlashCommon.dateOfMilliseconds(_loc2_)) + "\n");
      this.save();
      this.unload();
   }
   function setPrivacy(checkForUpdates, allowStatistics)
   {
      this.load();
      this.sharedObject.data.allowStatistics = allowStatistics;
      this.sharedObject.data.checkForUpdates = checkForUpdates;
      this.debug("setting statistics to " + allowStatistics.toString() + "\n");
      this.debug("setting updates to " + checkForUpdates.toString() + "\n");
      this.save();
      this.unload();
   }
   function reset()
   {
      this.debug("Preferences: resetting\n");
      this.sharedObject.clear();
   }
   function save()
   {
      this.debug("Preferences: Saving shared object\n");
      this.sharedObject.flush();
   }
   function incrementVisit()
   {
      this.debug("Preferences: Incrementing number of visits\n");
      this.sharedObject.data.userTotalSessions += 1;
      if(this.sharedObject.data.hasOwnProperty(this.FIELD_VISITS_EVER))
      {
         this.sharedObject.data[this.FIELD_VISITS_EVER] += 1;
      }
      else
      {
         this.sharedObject.data[this.FIELD_VISITS_EVER] = 1;
      }
      if(this.sharedObject.data.hasOwnProperty(this.FIELD_VISITS_SINCE))
      {
         this.sharedObject.data[this.FIELD_VISITS_SINCE] += 1;
      }
      else
      {
         this.sharedObject.data[this.FIELD_VISITS_SINCE] = 1;
      }
   }
   function initUpdateInfo()
   {
      if(!this.sharedObject.data.hasOwnProperty(this.FIELD_SKIPPED_REVISION))
      {
         this.sharedObject.data[this.FIELD_SKIPPED_REVISION] = 0;
      }
      if(!this.sharedObject.data.hasOwnProperty(this.FIELD_ASK_LATER))
      {
         this.sharedObject.data[this.FIELD_ASK_LATER] = 0;
      }
   }
   function resetSince()
   {
      _level0.debug("Preferences: resetting visits since\n");
      this.load();
      this.sharedObject.data[this.FIELD_VISITS_SINCE] = 0;
      this.save();
      this.unload();
   }
   function visitsEver()
   {
      return this.sharedObject.data[this.FIELD_VISITS_EVER];
   }
   function visitsSince()
   {
      return this.sharedObject.data[this.FIELD_VISITS_SINCE];
   }
   function getUserTime()
   {
      return this.sharedObject.data.userPreferencesFileCreationTime;
   }
   function getUserTotalSessions()
   {
      return this.sharedObject.data.userTotalSessions;
   }
   function simAskLaterElapsed()
   {
      this.load();
      var _loc2_ = this.sharedObject.data[this.FIELD_ASK_LATER];
      this.unload();
      return new Date().valueOf() - _loc2_;
   }
   function installationAskLaterElapsed()
   {
      this.load();
      var _loc2_ = this.sharedObject.data[FIELD_INSTALLATION_ASK_LATER];
      this.unload();
      return new Date().valueOf() - _loc2_;
   }
   function onKeyDown()
   {
      if(!this.common.getDev())
      {
         return undefined;
      }
      if(Key.getCode() == 119 && Key.isDown(16))
      {
         this.debug("Preferences: Manually resetting shared data\n");
         this.load();
         this.reset();
         this.unload();
      }
   }
}
